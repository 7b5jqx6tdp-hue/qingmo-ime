//! 从墨山留白 SVG 母版生成应用 iconset、透明菜单模板和静态预览；只依赖系统 AppKit。
import AppKit

guard CommandLine.arguments.count == 2 else {
    fatalError("用法：swift tools/qingmo/icon.swift <iconset 目录>（在仓库根目录运行）")
}
let directory = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
let ink = NSColor(srgbRed: 35 / 255, green: 63 / 255, blue: 67 / 255, alpha: 1)
let paper = NSColor(srgbRed: 245 / 255, green: 242 / 255, blue: 234 / 255, alpha: 1)

// 只实现母版实际使用的绝对路径命令，遇到其他 SVG 语法直接报错，避免静默生成错误图标。
func loadPaths() throws -> [CGPath] {
    let svg = try String(contentsOfFile: "assets/branding/mark.svg", encoding: .utf8)
    let expression = try NSRegularExpression(pattern: #"<path\s+d="([^"]+)""#)
    let matches = expression.matches(in: svg, range: NSRange(svg.startIndex..., in: svg))
    guard !matches.isEmpty else { fatalError("SVG 母版缺少路径") }
    return matches.map { match in
        let data = String(svg[Range(match.range(at: 1), in: svg)!])
        let allowed = CharacterSet(charactersIn: "MCLZ0123456789.-, \n\t\r")
        precondition(data.unicodeScalars.allSatisfy(allowed.contains), "SVG 含不支持的路径命令")
        let tokens = data.replacingOccurrences(of: ",", with: " ")
            .split(whereSeparator: { $0.isWhitespace }).map(String.init)
        let path = CGMutablePath()
        var index = 0
        func number() -> CGFloat {
            precondition(index < tokens.count, "SVG 路径缺少坐标")
            guard let value = Double(tokens[index]) else { fatalError("无效的 SVG 坐标") }
            index += 1
            return CGFloat(value)
        }
        while index < tokens.count {
            let command = tokens[index]
            index += 1
            switch command {
            case "M": path.move(to: CGPoint(x: number(), y: number()))
            case "L": path.addLine(to: CGPoint(x: number(), y: number()))
            case "C":
                let first = CGPoint(x: number(), y: number())
                let second = CGPoint(x: number(), y: number())
                let end = CGPoint(x: number(), y: number())
                path.addCurve(to: end, control1: first, control2: second)
            case "Z": path.closeSubpath()
            default: fatalError("不支持的 SVG 命令：\(command)")
            }
        }
        return path
    }
}

let paths = try loadPaths()

func drawMark(in rect: CGRect, color: NSColor, small: Bool = false) {
    let context = NSGraphicsContext.current!.cgContext
    context.saveGState()
    context.translateBy(x: rect.minX, y: rect.maxY)
    context.scaleBy(x: rect.width / 128, y: -rect.height / 128)
    context.setFillColor(color.cgColor)
    for (index, path) in paths.enumerated() {
        context.saveGState()
        // 小尺寸略微拉开远峰与主峰，保留两峰之间的透明缝隙。
        if small && index == 1 { context.translateBy(x: 2, y: 1.5) }
        context.addPath(path)
        context.fillPath()
        context.restoreGState()
    }
    context.restoreGState()
}

func drawAppIcon(in rect: CGRect) {
    let inset = rect.insetBy(dx: rect.width * 0.10, dy: rect.height * 0.10)
    paper.setFill()
    NSBezierPath(roundedRect: inset, xRadius: inset.width * 0.23, yRadius: inset.height * 0.23).fill()
    drawMark(in: rect.insetBy(dx: rect.width * 0.23, dy: rect.height * 0.23), color: ink)
}

func bitmap(width: Int, height: Int, logicalSize: NSSize? = nil, draw: () -> Void) -> NSBitmapImageRep {
    let image = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
    NSGraphicsContext.current!.cgContext.clear(CGRect(x: 0, y: 0, width: width, height: height))
    draw()
    NSGraphicsContext.restoreGraphicsState()
    // 调用方按像素绘制；最后再写入 point 尺寸，避免 AppKit 的 CTM 对 Retina 图重复放大。
    image.size = logicalSize ?? NSSize(width: width, height: height)
    return image
}

func writePNG(_ image: NSBitmapImageRep, name: String) throws {
    try image.representation(using: .png, properties: [:])!.write(to: directory.appendingPathComponent(name))
}

for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = size * scale
        let image = bitmap(width: pixels, height: pixels) {
            drawAppIcon(in: CGRect(x: 0, y: 0, width: pixels, height: pixels))
        }
        let suffix = scale == 1 ? "" : "@2x"
        try writePNG(image, name: "icon_\(size)x\(size)\(suffix).png")
    }
}

for scale in [1, 2] {
    let pixels = 16 * scale
    let image = bitmap(width: pixels, height: pixels, logicalSize: NSSize(width: 16, height: 16)) {
        drawMark(in: CGRect(x: 0, y: 0, width: pixels, height: pixels), color: .black, small: true)
    }
    try writePNG(image, name: scale == 1 ? "qingmo-menu.png" : "qingmo-menu@2x.png")
}

// 沿用青简与鼠须管的 22×16pt PDF 模板通道，不依赖多帧 TIFF 的解码与倍率选择。
let menuFile = directory.appendingPathComponent("qingmo-menu.pdf")
let pdfData = NSMutableData()
var mediaBox = CGRect(x: 0, y: 0, width: 22, height: 16)
let consumer = CGDataConsumer(data: pdfData as CFMutableData)!
let pdf = CGContext(consumer: consumer, mediaBox: &mediaBox, nil)!
pdf.beginPDFPage(nil)
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(cgContext: pdf, flipped: false)
drawMark(in: CGRect(x: 3, y: 0, width: 16, height: 16), color: .black, small: true)
NSGraphicsContext.restoreGraphicsState()
pdf.endPDFPage()
pdf.closePDF()
try (pdfData as Data).write(to: menuFile)
let menuImage = NSImage(contentsOf: menuFile)!
let legacyTIFF = directory.appendingPathComponent("qingmo-menu.tiff")
if FileManager.default.fileExists(atPath: legacyTIFF.path) {
    try FileManager.default.removeItem(at: legacyTIFF)
}

func label(_ text: String, x: CGFloat, y: CGFloat, size: CGFloat = 16, color: NSColor = .secondaryLabelColor) {
    (text as NSString).draw(at: NSPoint(x: x, y: y), withAttributes: [
        .font: NSFont.systemFont(ofSize: size), .foregroundColor: color,
    ])
}

// 这张图仅是静态渲染预览，不能作为 macOS 菜单栏或真实按键验收的证据。
let preview = bitmap(width: 1120, height: 520) {
    NSColor(srgbRed: 0.97, green: 0.96, blue: 0.94, alpha: 1).setFill()
    NSBezierPath(rect: NSRect(x: 0, y: 0, width: 1120, height: 520)).fill()
    label("青墨 · 墨山留白", x: 44, y: 454, size: 28, color: ink)
    drawAppIcon(in: CGRect(x: 20, y: 100, width: 310, height: 310))
    label("应用图标", x: 132, y: 92, color: ink)
    for (row, background) in [NSColor.white, ink].enumerated() {
        let y = CGFloat(row == 0 ? 238 : 90)
        background.setFill()
        NSBezierPath(roundedRect: NSRect(x: 380, y: y, width: 690, height: 126), xRadius: 18, yRadius: 18).fill()
        let foreground: NSColor = row == 0 ? ink : .white
        label(row == 0 ? "浅色背景" : "深色背景", x: 404, y: y + 48, color: foreground)
        for (index, size) in [16, 18, 24, 32].enumerated() {
            let x = CGFloat(560 + index * 124)
            let width = CGFloat(size) * 22 / 16
            // 预览读取最终 PDF，再按 alpha 模拟着色，避免另行绘制掩盖导出缺陷。
            let sample = bitmap(width: Int(width * 2), height: size * 2) {
                let rect = NSRect(x: 0, y: 0, width: width * 2, height: CGFloat(size * 2))
                menuImage.draw(in: rect)
                NSGraphicsContext.current!.cgContext.setBlendMode(.sourceIn)
                foreground.setFill()
                NSBezierPath(rect: rect).fill()
            }
            let image = NSImage(size: NSSize(width: width, height: CGFloat(size)))
            sample.size = image.size
            image.addRepresentation(sample)
            image.draw(in: NSRect(x: x, y: y + 52, width: width, height: CGFloat(size)))
            label("\(size) pt", x: x - 4, y: y + 20, size: 13, color: foreground)
        }
    }
    label("静态预览 · 菜单栏使用透明单色模板 · 实际系统显示待验收", x: 380, y: 32, size: 14, color: ink)
}
try writePNG(preview, name: "preview.png")
print("已生成应用 iconset、22×16pt 菜单 PDF 模板与静态预览：\(directory.path)")
