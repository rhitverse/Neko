package app.neko.live

import android.app.Activity
import android.app.WallpaperManager
import android.content.ComponentName
import android.content.Intent
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class ApplyWallpaperArgs {
  lateinit var file: String
  lateinit var kind: String
  var start: Double = 0.0
  var end: Double = 0.0
  var sound: Boolean = false
  var volume: Double = 0.5
}

@InvokeArg
class SetAudioArgs {
  var sound: Boolean = false
  var volume: Double = 0.5
}

@TauriPlugin
class WallpaperPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun apply(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(ApplyWallpaperArgs::class.java)
      val file = File(args.file)
      require(file.isFile && file.canRead()) { "Neko couldn't open that wallpaper file." }
      require(args.kind == "video" || args.kind == "picture") { "Unsupported wallpaper type." }

      activity.getSharedPreferences("neko_wallpaper", Activity.MODE_PRIVATE).edit()
        .putString("file", file.absolutePath)
        .putString("kind", args.kind)
        .putFloat("start", args.start.toFloat().coerceAtLeast(0f))
        .putFloat("end", args.end.toFloat().coerceAtLeast(0f))
        .putBoolean("sound", args.sound)
        .putFloat("volume", args.volume.toFloat().coerceIn(0f, 1f))
        .putLong("updated_at", System.nanoTime())
        .apply()

      val intent = Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER).apply {
        putExtra(
          WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT,
          ComponentName(activity, NekoLiveWallpaperService::class.java),
        )
      }
      activity.startActivity(intent)
      invoke.resolve(JSObject())
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't open the wallpaper preview.")
    }
  }

  @Command
  fun setAudio(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(SetAudioArgs::class.java)
      activity.getSharedPreferences("neko_wallpaper", Activity.MODE_PRIVATE).edit()
        .putBoolean("sound", args.sound)
        .putFloat("volume", args.volume.toFloat().coerceIn(0f, 1f))
        .apply()
      invoke.resolve(JSObject())
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't update video audio.")
    }
  }
}
