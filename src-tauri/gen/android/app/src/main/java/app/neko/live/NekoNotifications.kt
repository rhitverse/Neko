package app.neko.live

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import java.util.concurrent.atomic.AtomicInteger

object NekoNotifications {
  private const val CHANNEL_ID = "neko_wallpaper"
  private const val PREFERENCES = "neko_wallpaper"
  private const val DOWNLOAD_DONE = "notify_download_done"
  private const val WALLPAPER_APPLIED = "notify_wallpaper_applied"
  private const val WALLPAPER_PROBLEM = "notify_wallpaper_problem"
  private val nextId = AtomicInteger(1)

  fun configure(context: Context, downloadDone: Boolean, wallpaperApplied: Boolean, wallpaperProblem: Boolean): Boolean {
    context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE).edit()
      .putBoolean(DOWNLOAD_DONE, downloadDone)
      .putBoolean(WALLPAPER_APPLIED, wallpaperApplied)
      .putBoolean(WALLPAPER_PROBLEM, wallpaperProblem)
      .apply()
    return allowed(context)
  }

  fun allowed(context: Context): Boolean {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
      context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED
    ) return false
    return context.getSystemService(NotificationManager::class.java).areNotificationsEnabled()
  }

  fun openSettings(activity: Activity) {
    val intent = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
        .putExtra(Settings.EXTRA_APP_PACKAGE, activity.packageName)
    } else {
      Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:${activity.packageName}"))
    }
    activity.startActivity(intent)
  }

  fun post(context: Context, event: String, name: String): Boolean {
    val enabled = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE).getBoolean(
      when (event) {
        "downloadDone" -> DOWNLOAD_DONE
        "wallpaperApplied" -> WALLPAPER_APPLIED
        "wallpaperProblem" -> WALLPAPER_PROBLEM
        else -> return false
      },
      false,
    )
    if (!enabled || !allowed(context)) return false

    val title: String
    val message: String
    when (event) {
      "downloadDone" -> {
        title = "Wallpaper saved"
        message = "$name is ready in Yours."
      }
      "wallpaperApplied" -> {
        title = "Wallpaper applied"
        message = "$name is now on your phone."
      }
      else -> {
        title = "Wallpaper problem"
        message = "$name couldn't play. Open Neko to choose another wallpaper."
      }
    }

    val manager = context.getSystemService(NotificationManager::class.java)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      manager.createNotificationChannel(
        NotificationChannel(CHANNEL_ID, "Neko wallpaper", NotificationManager.IMPORTANCE_DEFAULT),
      )
    }
    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(context, CHANNEL_ID)
    } else {
      Notification.Builder(context)
    }
    manager.notify(
      nextId.getAndIncrement(),
      builder.setSmallIcon(android.R.drawable.ic_dialog_info)
        .setContentTitle(title)
        .setContentText(message)
        .setAutoCancel(true)
        .build(),
    )
    return true
  }
}
