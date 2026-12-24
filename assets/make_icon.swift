import AppKit
import Foundation

// Applies an authentic macOS Big Sur / Sequoia squircle mask with true RGBA transparency
// to assets/icon_raw.png and saves the final 512x512 icon to assets/icon.png.
let inputPath = "assets/icon_raw.png"
let outputPath = "assets/icon.png"

guard let srcImage = NSImage(contentsOfFile: inputPath) else {
    fputs("Erro: não foi possível abrir \(inputPath)\n", stderr)
    exit(1)
}

let canvasSize: CGFloat = 512
let inset: CGFloat = 46 // Standard Apple macOS icon padding (~9%)
let rect = NSRect(x: inset, y: inset, width: canvasSize - inset * 2, height: canvasSize - inset * 2)
let radius: CGFloat = rect.width * 0.2237 // Apple continuous corner ratio

guard let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: Int(canvasSize),
    pixelsHigh: Int(canvasSize),
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
) else {
    fputs("Erro ao criar bitmap RGBA\n", stderr)
    exit(1)
}

NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

// Clear to fully transparent
NSColor.clear.setFill()
NSRect(x: 0, y: 0, width: canvasSize, height: canvasSize).fill()

// Subtle macOS icon drop shadow
let shadow = NSShadow()
shadow.shadowColor = NSColor(calibratedWhite: 0.0, alpha: 0.35)
shadow.shadowOffset = NSSize(width: 0, height: -8)
shadow.shadowBlurRadius = 14

let squircle = NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius)

NSGraphicsContext.saveGraphicsState()
shadow.set()
NSColor.black.setFill()
squircle.fill()
NSGraphicsContext.restoreGraphicsState()

// Clip to squircle and draw the full-bleed Steam-inspired icon
NSGraphicsContext.saveGraphicsState()
squircle.addClip()
srcImage.draw(in: rect, from: .zero, operation: .sourceOver, fraction: 1.0)
NSGraphicsContext.restoreGraphicsState()

// Crisp subtle top/inner highlight stroke like native macOS icons
NSColor(calibratedWhite: 1.0, alpha: 0.14).setStroke()
squircle.lineWidth = 2.0
squircle.stroke()

NSGraphicsContext.restoreGraphicsState()

guard let pngData = rep.representation(using: .png, properties: [:]) else {
    fputs("Erro ao codificar PNG\n", stderr)
    exit(1)
}

do {
    try pngData.write(to: URL(fileURLWithPath: outputPath))
    print("Ícone macOS squircle salvo em \(outputPath)")
} catch {
    fputs("Erro ao salvar \(outputPath): \(error)\n", stderr)
    exit(1)
}
