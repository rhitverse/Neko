package app.neko.live

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.IOException
import java.util.UUID

@InvokeArg
class PickFilesArgs {
  var multiple: Boolean? = null
}

@TauriPlugin
class MediaPickerPlugin(private val activity: Activity) : Plugin(activity) {
  private val extensions = setOf("mp4", "m4v", "jpg", "jpeg", "png", "webp")

  @Command
  fun pick(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(PickFilesArgs::class.java)
      val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
        addCategory(Intent.CATEGORY_OPENABLE)
        type = "*/*"
        putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("image/*", "video/*"))
        putExtra(Intent.EXTRA_ALLOW_MULTIPLE, args.multiple ?: true)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      }
      startActivityForResult(invoke, intent, "pickResult")
    } catch (problem: Exception) {
      invoke.reject(problem.message ?: "Neko couldn't open Android Files.")
    }
  }

  @ActivityCallback
  fun pickResult(invoke: Invoke, result: ActivityResult) {
    if (result.resultCode == Activity.RESULT_CANCELED) {
      invoke.resolve(resultFor(emptyList()))
      return
    }
    if (result.resultCode != Activity.RESULT_OK) {
      invoke.reject("Neko couldn't read the selected files.")
      return
    }

    val copied = mutableListOf<File>()
    try {
      val data = result.data
      val uris = if (data?.clipData != null) {
        (0 until data.clipData!!.itemCount).map { data.clipData!!.getItemAt(it).uri }
      } else {
        listOfNotNull(data?.data)
      }
      val paths = uris.map { uri -> copyToCache(uri).also(copied::add).absolutePath }
      invoke.resolve(resultFor(paths))
    } catch (problem: Exception) {
      copied.forEach { it.parentFile?.deleteRecursively() }
      invoke.reject(problem.message ?: "Neko couldn't read the selected file.")
    }
  }

  private fun copyToCache(uri: Uri): File {
    val displayName = activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
      if (!cursor.moveToFirst()) null else {
        val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (index < 0) null else cursor.getString(index)
      }
    } ?: uri.lastPathSegment ?: "wallpaper"
    val name = displayName.replace('\\', '/').substringAfterLast('/')
    val namedExtension = name.substringAfterLast('.', "").lowercase()
    val mimeExtension = MimeTypeMap.getSingleton().getExtensionFromMimeType(activity.contentResolver.getType(uri))?.lowercase()
    val extension = (namedExtension.takeIf(extensions::contains) ?: mimeExtension?.takeIf(extensions::contains))
      ?: throw IOException("Choose an MP4, M4V, JPG, PNG, or WebP file.")
    val stem = name.substringBeforeLast('.', name).replace(Regex("[^\\p{L}\\p{N}._ -]"), "_").take(120).ifBlank { "wallpaper" }
    val folder = File(activity.externalCacheDir ?: activity.cacheDir, "neko-import/${UUID.randomUUID()}")
    if (!folder.mkdirs()) throw IOException("Neko couldn't prepare the selected file.")
    val target = File(folder, "$stem.$extension")
    try {
      val input = activity.contentResolver.openInputStream(uri) ?: throw IOException("The selected file is no longer available.")
      input.use { source -> target.outputStream().use { source.copyTo(it) } }
      return target
    } catch (problem: Exception) {
      folder.deleteRecursively()
      throw problem
    }
  }

  private fun resultFor(paths: List<String>) = JSObject().apply {
    put("files", JSArray.from(paths.toTypedArray()))
  }
}
