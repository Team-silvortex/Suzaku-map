package dev.suzaku.android.ime

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.ImageFormat
import android.graphics.Matrix
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.media.Image
import android.media.ImageReader
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.Surface

/** A private, low-rate viewfinder. Only a Y plane is examined, on its own
 * worker. There is no camera intent, gallery, storage or networking client. */
internal class PairingCamera(
    private val activity: Activity,
    private val show: (Bitmap) -> Unit,
    private val result: (String?) -> Unit,
) {
    private val thread = HandlerThread("SuzakuQrCamera").apply { start() }
    private val worker = Handler(thread.looper)
    private var camera: CameraDevice? = null
    private var reader: ImageReader? = null
    @Volatile private var closed = false
    private var lastScan = 0L
    private var rotation = 0

    @Suppress("DEPRECATION")
    fun start() {
        val screen = when (activity.windowManager.defaultDisplay.rotation) {
            Surface.ROTATION_90 -> 90
            Surface.ROTATION_180 -> 180
            Surface.ROTATION_270 -> 270
            else -> 0
        }
        worker.post {
            try {
                if (closed) return@post
                if (activity.checkSelfPermission(Manifest.permission.CAMERA) !=
                    PackageManager.PERMISSION_GRANTED
                ) return@post complete(null)
                val manager = activity.getSystemService(Context.CAMERA_SERVICE) as CameraManager
                val id = manager.cameraIdList.firstOrNull {
                    manager.getCameraCharacteristics(it).get(CameraCharacteristics.LENS_FACING) ==
                        CameraCharacteristics.LENS_FACING_BACK
                } ?: manager.cameraIdList.firstOrNull() ?: return@post complete(null)
                val details = manager.getCameraCharacteristics(id)
                rotation = ((details.get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 0) - screen + 360) % 360
                val stream = details.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
                    ?: return@post complete(null)
                val size = stream.getOutputSizes(ImageFormat.YUV_420_888)
                    ?.filter { it.width in 320..1280 && it.height in 240..960 }
                    ?.maxByOrNull { it.width * it.height } ?: return@post complete(null)
                reader = ImageReader.newInstance(size.width, size.height, ImageFormat.YUV_420_888, 2).apply {
                    setOnImageAvailableListener(::frame, worker)
                }
                manager.openCamera(id, object : CameraDevice.StateCallback() {
                    override fun onOpened(device: CameraDevice) {
                        if (closed) return device.close()
                        camera = device
                        try {
                            val target = checkNotNull(reader).surface
                            val request = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW).apply {
                                addTarget(target)
                            }.build()
                            device.createCaptureSession(listOf(target), object : CameraCaptureSession.StateCallback() {
                                override fun onConfigured(session: CameraCaptureSession) {
                                    if (closed) return session.close()
                                    try {
                                        session.setRepeatingRequest(request, null, worker)
                                    } catch (_: Exception) { complete(null) }
                                }
                                override fun onConfigureFailed(session: CameraCaptureSession) = complete(null)
                            }, worker)
                        } catch (_: Exception) { complete(null) }
                    }

                    override fun onDisconnected(device: CameraDevice) {
                        device.close()
                        complete(null)
                    }

                    override fun onError(device: CameraDevice, error: Int) = onDisconnected(device)
                }, worker)
            } catch (_: Exception) { complete(null) }
        }
    }

    private fun frame(source: ImageReader) {
        if (closed) return
        try {
            source.acquireLatestImage()?.use { image ->
                val now = SystemClock.elapsedRealtime()
                if (now - lastScan < 200) return
                lastScan = now
                val w = image.width
                val h = image.height
                val bytes = luminance(image)
                try {
                    val scanned = OfflinePairing.scan(w, h, bytes)
                    if (scanned != null) return complete(scanned)
                    // Sample the grayscale preview without copying full ARGB frames.
                    val scale = maxOf(1, w / 400)
                    val width = w / scale
                    val height = h / scale
                    val argb = IntArray(width * height) { i ->
                        val y = bytes[(i / width * w + i % width) * scale].toInt() and 255
                        (0xff shl 24) or (y * 0x010101)
                    }
                    val raw = Bitmap.createBitmap(argb, width, height, Bitmap.Config.ARGB_8888)
                    val preview = if (rotation == 0) raw else Bitmap.createBitmap(
                        raw, 0, 0, width, height, Matrix().apply { setRotate(rotation.toFloat()) }, false,
                    )
                    activity.runOnUiThread { if (!closed) show(preview) }
                } finally {
                    bytes.fill(0)
                }
            }
        } catch (_: Exception) { complete(null) }
    }

    private fun luminance(image: Image): ByteArray {
        val plane = image.planes[0]
        val data = plane.buffer
        check(plane.pixelStride == 1)
        val start = data.position()
        return ByteArray(image.width * image.height).also { bytes ->
            repeat(image.height) { row ->
                data.position(start + row * plane.rowStride)
                data.get(bytes, row * image.width, image.width)
            }
        }
    }

    private fun complete(value: String?) {
        if (closed) return
        close()
        activity.runOnUiThread { result(value) }
    }

    fun close() {
        if (closed) return
        closed = true
        worker.post {
            camera?.close()
            reader?.close()
            thread.quitSafely()
        }
    }
}
