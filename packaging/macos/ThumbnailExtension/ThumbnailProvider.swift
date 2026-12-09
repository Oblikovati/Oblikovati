// SPDX-License-Identifier: GPL-2.0-only
import CoreGraphics
import Foundation
import QuickLookThumbnailing

final class ThumbnailProvider: QLThumbnailProvider {
    override func provideThumbnail(
        for request: QLFileThumbnailRequest,
        _ handler: @escaping (QLThumbnailReply?, Error?) -> Void
    ) {
        let maxEdge = UInt32(
            max(1.0, min(2048.0, max(request.maximumSize.width, request.maximumSize.height) * request.scale))
        )
        var buffer = ObkThumbnailBuffer(width: 0, height: 0, data: nil, len: 0)
        let status = request.fileURL.path.withCString { cPath in
            obk_thumbnail_render_path(cPath, maxEdge, &buffer)
        }
        guard status == OBK_THUMB_OK, let ptr = buffer.data, buffer.len > 0 else {
            handler(nil, nil)
            return
        }
        defer { obk_thumbnail_free(buffer) }

        let width = Int(buffer.width)
        let height = Int(buffer.height)
        let data = Data(bytes: ptr, count: buffer.len)
        guard
            let provider = CGDataProvider(data: data as CFData),
            let image = CGImage(
                width: width,
                height: height,
                bitsPerComponent: 8,
                bitsPerPixel: 32,
                bytesPerRow: width * 4,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                provider: provider,
                decode: nil,
                shouldInterpolate: true,
                intent: .defaultIntent
            )
        else {
            handler(nil, nil)
            return
        }

        let contextSize = CGSize(
            width: CGFloat(width) / max(request.scale, 1.0),
            height: CGFloat(height) / max(request.scale, 1.0)
        )
        let reply = QLThumbnailReply(contextSize: contextSize) { context -> Bool in
            context.draw(image, in: CGRect(origin: .zero, size: contextSize))
            return true
        }
        handler(reply, nil)
    }
}
