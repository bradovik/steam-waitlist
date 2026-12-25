#import <Foundation/Foundation.h>
#import <AppKit/AppKit.h>
#import <UserNotifications/UserNotifications.h>
#import <ServiceManagement/ServiceManagement.h>

@interface WaitlistNotificationDelegate : NSObject <UNUserNotificationCenterDelegate>
@end

@implementation WaitlistNotificationDelegate
- (void)userNotificationCenter:(UNUserNotificationCenter *)center
       willPresentNotification:(UNNotification *)notification
         withCompletionHandler:(void (^)(UNNotificationPresentationOptions options))completionHandler {
    (void)center;
    (void)notification;
    if (@available(macOS 11.0, *)) {
        completionHandler(UNNotificationPresentationOptionBanner | UNNotificationPresentationOptionList | UNNotificationPresentationOptionSound);
    } else {
        completionHandler(UNNotificationPresentationOptionSound);
    }
}
@end

static WaitlistNotificationDelegate *g_waitlist_notif_delegate = nil;

static BOOL waitlist_has_app_bundle(void) {
    NSString *bundleId = [[NSBundle mainBundle] bundleIdentifier];
    return bundleId != nil && [bundleId length] > 0;
}

static void waitlist_ensure_notif_delegate(UNUserNotificationCenter *center) {
    if (g_waitlist_notif_delegate == nil) {
        g_waitlist_notif_delegate = [[WaitlistNotificationDelegate alloc] init];
    }
    if (center.delegate == nil) {
        center.delegate = g_waitlist_notif_delegate;
    }
}

static void waitlist_macos_fallback_osascript(NSString *title, NSString *body) {
    NSString *escTitle = [[title stringByReplacingOccurrencesOfString:@"\\" withString:@"\\\\"]
        stringByReplacingOccurrencesOfString:@"\"" withString:@"\\\""];
    NSString *escBody = [[body stringByReplacingOccurrencesOfString:@"\\" withString:@"\\\\"]
        stringByReplacingOccurrencesOfString:@"\"" withString:@"\\\""];
    NSString *script = [NSString stringWithFormat:@"display notification \"%@\" with title \"%@\" sound name \"Glass\"",
                                                  escBody, escTitle];
    NSTask *task = [[NSTask alloc] init];
    task.executableURL = [NSURL fileURLWithPath:@"/usr/bin/osascript"];
    task.arguments = @[@"-e", script];
    [task launchAndReturnError:nil];
}

/// Proactively requests macOS notification authorization via UserNotifications framework.
void waitlist_macos_request_notification_permission(void) {
    if (!waitlist_has_app_bundle()) {
        return;
    }
    @autoreleasepool {
        @try {
            UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];
            waitlist_ensure_notif_delegate(center);
            UNAuthorizationOptions options = (UNAuthorizationOptionAlert | UNAuthorizationOptionSound);
            [center requestAuthorizationWithOptions:options
                                  completionHandler:^(BOOL granted, NSError * _Nullable error) {
                (void)granted;
                (void)error;
            }];
        } @catch (NSException *exception) {
            (void)exception;
        }
    }
}

/// Sends a notification using Apple's official UserNotifications framework (`UNUserNotificationCenter`).
/// If macOS denies/blocks UNUserNotificationCenter (for example on an unsigned local build),
/// automatically falls back to osascript so notifications still deliver reliably.
int waitlist_macos_send_notification(const char *title_utf8, const char *body_utf8) {
    if (!title_utf8 || !body_utf8 || !waitlist_has_app_bundle()) {
        return 0;
    }

    @autoreleasepool {
        @try {
            NSString *title = [NSString stringWithUTF8String:title_utf8];
            NSString *body = [NSString stringWithUTF8String:body_utf8];
            if (!title || !body) {
                return 0;
            }

            UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];
            waitlist_ensure_notif_delegate(center);
            UNAuthorizationOptions options = (UNAuthorizationOptionAlert | UNAuthorizationOptionSound);

            [center requestAuthorizationWithOptions:options
                                  completionHandler:^(BOOL granted, NSError * _Nullable error) {
                if (!granted || error != nil) {
                    waitlist_macos_fallback_osascript(title, body);
                    return;
                }

                UNMutableNotificationContent *content = [[UNMutableNotificationContent alloc] init];
                content.title = title;
                content.body = body;
                content.sound = [UNNotificationSound defaultSound];

                NSString *identifier = [[NSUUID UUID] UUIDString];
                UNNotificationRequest *request =
                    [UNNotificationRequest requestWithIdentifier:identifier
                                                         content:content
                                                         trigger:nil];

                [center addNotificationRequest:request withCompletionHandler:^(NSError * _Nullable addError) {
                    if (addError != nil) {
                        waitlist_macos_fallback_osascript(title, body);
                    }
                }];
            }];

            return 1;
        } @catch (NSException *exception) {
            (void)exception;
            return 0;
        }
    }
}

/// Enables or disables Launch at Login using Apple's official `SMAppService.mainAppService` (macOS 13+).
/// Returns:
///   1 = succeeded via SMAppService
///   0 = fallback needed (not inside a .app bundle or macOS < 13)
///  -1 = SMAppService returned an error
int waitlist_macos_set_launch_at_login(int enabled) {
    if (!waitlist_has_app_bundle()) {
        return 0;
    }

    @autoreleasepool {
        if (@available(macOS 13.0, *)) {
            @try {
                SMAppService *service = [SMAppService mainAppService];
                NSError *error = nil;
                BOOL ok = NO;
                if (enabled != 0) {
                    if (service.status == SMAppServiceStatusEnabled) {
                        ok = YES;
                    } else {
                        ok = [service registerAndReturnError:&error];
                    }
                } else {
                    if (service.status == SMAppServiceStatusNotRegistered) {
                        ok = YES;
                    } else {
                        ok = [service unregisterAndReturnError:&error];
                    }
                }
                return ok ? 1 : -1;
            } @catch (NSException *exception) {
                (void)exception;
                return -1;
            }
        }
        return 0;
    }
}

/// Shows or hides the macOS Dock icon using Apple's official `NSApplicationActivationPolicy`:
/// - `visible != 0` -> `NSApplicationActivationPolicyRegular` (visible in Dock & App Switcher)
/// - `visible == 0` -> `NSApplicationActivationPolicyAccessory` (hidden from Dock, stays active in Menu Bar)
void waitlist_macos_set_dock_icon_visible(int visible) {
    dispatch_async(dispatch_get_main_queue(), ^{
        NSApplication *app = [NSApplication sharedApplication];
        if (visible != 0) {
            [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        } else {
            [app setActivationPolicy:NSApplicationActivationPolicyAccessory];
        }
    });
}

/// Detects if macOS launched this app automatically as a Login Item (via SMAppService).
/// Checks the official AppleEvent `keyAEPropData` ('prdt') == `keyAELaunchedAsLogInItem` ('lgit').
int waitlist_macos_launched_at_login(void) {
    @autoreleasepool {
        @try {
            NSAppleEventDescriptor *event =
                [[NSAppleEventManager sharedAppleEventManager] currentAppleEvent];
            if (event == nil) {
                return 0;
            }
            // keyAEPropData = 'prdt' (0x70726474), keyAELaunchedAsLogInItem = 'lgit' (0x6C676974)
            NSAppleEventDescriptor *prop = [event paramDescriptorForKeyword:0x70726474];
            if (prop != nil && [prop enumCodeValue] == 0x6C676974) {
                return 1;
            }
        } @catch (NSException *exception) {
            (void)exception;
        }
        return 0;
    }
}
