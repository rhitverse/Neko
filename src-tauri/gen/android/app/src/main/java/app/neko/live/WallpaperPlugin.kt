package app.neko.live

import android.app.Activity
import android.app.WallpaperManager
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import app.tauri.annotation.Command
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import androidx.activity.result.ActivityResult
import java.io.File

@InvokeArg
class ApplyWallpaperArgs {
  lateinit var file: String
  var name: String = ""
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

@InvokeArg
class NotificationSettingsArgs {
  var downloadDone: Boolean = false
  var wallpaperApplied: Boolean = false
  var wallpaperProblem: Boolean = false
}

@InvokeArg
class NotificationArgs {
  lateinit var event: String
  lateinit var name: String
}

@TauriPlugin
class WallpaperPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun apply(invoke: Invoke) {
    var wallpaperName = "Wallpaper"
    try {
      val args = invoke.parseArgs(ApplyWallpaperArgs::class.java)
      val file = File(args.file)
      wallpaperName = args.name.ifBlank { file.name }
      require(file.isFile && file.canRead()) { "Neko couldn't open that wallpaper file." }
      require(args.kind == "video" || args.kind == "picture") { "Unsupported wallpaper type." }

      activity.getSharedPreferences("neko_wallpaper", Activity.MODE_PRIVATE).edit()
        .putString("file", file.absolutePath)
        .putString("name", wallpaperName)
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
      startActivityForResult(invoke, intent, "applyResult")
    } catch (problem: Exception) {
      NekoNotifications.post(activity, "wallpaperProblem", wallpaperName)
      invoke.reject(problem.message ?: "Neko couldn't open the wallpaper preview.")
    }
  }

  @ActivityCallback
  fun applyResult(invoke: Invoke, result: ActivityResult) {
    val applied = result.resultCode == Activity.RESULT_OK
    if (applied) {
      val name = activity.getSharedPreferences("neko_wallpaper", Activity.MODE_PRIVATE)
        .getString("name", "Your wallpaper") ?: "Your wallpaper"
      NekoNotifications.post(activity, "wallpaperApplied", name)
    }
    invoke.resolve(JSObject().apply { put("applied", applied) })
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

  @Command
  fun setNotificationSettings(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(NotificationSettingsArgs::class.java)
      val allowed = NekoNotifications.configure(activity, args.downloadDone, args.wallpaperApplied, args.wallpaperProblem)
      invoke.resolve(JSObject().apply { put("allowed", allowed) })
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't update notification settings.")
    }
  }

  @Command
  fun notificationStatus(invoke: Invoke) {
    invoke.resolve(JSObject().apply { put("allowed", NekoNotifications.allowed(activity)) })
  }

  @Command
  fun openNotificationSettings(invoke: Invoke) {
    try {
      NekoNotifications.openSettings(activity)
      invoke.resolve(JSObject())
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't open Android notification settings.")
    }
  }

  @Command
  fun openDeveloperRepository(invoke: Invoke) {
    try {
      activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/rhitverse/Neko")))
      invoke.resolve(JSObject())
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't open the developer repository.")
    }
  }

  @Command
  fun notify(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(NotificationArgs::class.java)
      val sent = NekoNotifications.post(activity, args.event, args.name)
      invoke.resolve(JSObject().apply { put("sent", sent) })
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't show the notification.")
    }
  }
}
