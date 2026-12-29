package app.neko.live

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Rect
import android.media.MediaPlayer
import android.os.Handler
import android.os.Looper
import android.service.wallpaper.WallpaperService
import android.util.Log
import android.view.SurfaceHolder
import java.io.File

class NekoLiveWallpaperService : WallpaperService() {
  override fun onCreateEngine(): Engine = NekoEngine()

  private inner class NekoEngine : Engine() {
    private val preferences = getSharedPreferences("neko_wallpaper", MODE_PRIVATE)
    private var player: MediaPlayer? = null
    private var bitmap: Bitmap? = null
    private var prepared = false
    private var visible = false
    private var loopStart = 0
    private var loopEnd = 0
    private var reportedProblemFor: String? = null
    private val handler = Handler(Looper.getMainLooper())
    private val loopSegment = object : Runnable {
      override fun run() {
        val active = player ?: return
        if (!visible || !prepared || loopEnd <= loopStart) return
        if (active.currentPosition >= loopEnd) active.seekTo(loopStart)
        handler.postDelayed(this, 250)
      }
    }
    private val changes = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
      if (key == "updated_at") loadWallpaper()
      else if (key == "sound" || key == "volume") updateAudio()
    }

    override fun onCreate(surfaceHolder: SurfaceHolder) {
      super.onCreate(surfaceHolder)
      preferences.registerOnSharedPreferenceChangeListener(changes)
      loadWallpaper()
    }

    override fun onSurfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
      super.onSurfaceChanged(holder, format, width, height)
      if (preferences.getString("kind", "picture") == "video") loadWallpaper() else drawPicture()
    }

    override fun onVisibilityChanged(isVisible: Boolean) {
      visible = isVisible
      val active = player
      if (isVisible && prepared) {
        if (active != null && !active.isPlaying) active.start()
        else if (active == null) drawPicture()
        handler.removeCallbacks(loopSegment)
        handler.post(loopSegment)
      } else if (active?.isPlaying == true) {
        active.pause()
        handler.removeCallbacks(loopSegment)
      }
    }

    override fun onDestroy() {
      handler.removeCallbacksAndMessages(null)
      preferences.unregisterOnSharedPreferenceChangeListener(changes)
      releaseWallpaper()
      super.onDestroy()
    }

    private fun loadWallpaper() {
      releaseWallpaper()
      val file = preferences.getString("file", null)?.let(::File) ?: return
      if (!file.isFile) return
      reportedProblemFor = null
      if (preferences.getString("kind", "picture") == "video") playVideo(file) else loadPicture(file)
    }

    private fun playVideo(file: File) {
      if (!surfaceHolder.surface.isValid) return
      loopStart = (preferences.getFloat("start", 0f) * 1000).toInt()
      loopEnd = (preferences.getFloat("end", 0f) * 1000).toInt()
      try {
        val next = MediaPlayer()
        player = next
        next.setSurface(surfaceHolder.surface)
        next.setDataSource(file.absolutePath)
        next.isLooping = loopEnd <= loopStart
        next.setVolume(audioVolume(), audioVolume())
        next.setVideoScalingMode(MediaPlayer.VIDEO_SCALING_MODE_SCALE_TO_FIT_WITH_CROPPING)
        next.setOnPreparedListener {
          prepared = true
          if (loopStart > 0) it.seekTo(loopStart)
          if (visible) {
            it.start()
            handler.post(loopSegment)
          }
        }
        next.setOnCompletionListener {
          it.seekTo(loopStart)
          if (visible) it.start()
        }
        next.setOnErrorListener { _, what, extra ->
          Log.e("NekoWallpaper", "Couldn't play the selected video wallpaper. ($what/$extra)")
          reportProblem(file)
          releaseWallpaper()
          true
        }
        next.prepareAsync()
      } catch (problem: Exception) {
        Log.e("NekoWallpaper", "Couldn't play the selected video wallpaper.", problem)
        reportProblem(file)
        releaseWallpaper()
      }
    }

    private fun audioVolume(): Float =
      if (preferences.getBoolean("sound", false)) preferences.getFloat("volume", 0.5f).coerceIn(0f, 1f) else 0f

    private fun updateAudio() {
      val volume = audioVolume()
      player?.setVolume(volume, volume)
    }

    private fun loadPicture(file: File) {
      bitmap = BitmapFactory.decodeFile(file.absolutePath)
      if (bitmap == null) {
        Log.e("NekoWallpaper", "Couldn't decode the selected picture wallpaper: ${file.name}")
        reportProblem(file)
        return
      }
      prepared = true
      if (visible) drawPicture()
    }

    private fun drawPicture() {
      val image = bitmap ?: return
      val holder = surfaceHolder
      var canvas: Canvas? = null
      try {
        canvas = holder.lockCanvas()
        if (canvas != null) {
          val scale = maxOf(canvas.width.toFloat() / image.width, canvas.height.toFloat() / image.height)
          val width = (image.width * scale).toInt()
          val height = (image.height * scale).toInt()
          val left = (canvas.width - width) / 2
          val top = (canvas.height - height) / 2
          canvas.drawBitmap(image, null, Rect(left, top, left + width, top + height), null)
        }
      } catch (problem: Exception) {
        Log.e("NekoWallpaper", "Couldn't draw the picture wallpaper.", problem)
        reportProblem(File(preferences.getString("file", "Your wallpaper") ?: "Your wallpaper"))
      } finally {
        if (canvas != null) holder.unlockCanvasAndPost(canvas)
      }
    }

    private fun releaseWallpaper() {
      prepared = false
      handler.removeCallbacks(loopSegment)
      player?.run {
        setSurface(null)
        release()
      }
      player = null
      bitmap?.recycle()
      bitmap = null
    }

    private fun reportProblem(file: File) {
      if (reportedProblemFor == file.absolutePath) return
      reportedProblemFor = file.absolutePath
      val name = preferences.getString("name", file.name) ?: file.name
      NekoNotifications.post(applicationContext, "wallpaperProblem", name)
    }
  }
}
