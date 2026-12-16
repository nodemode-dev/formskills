package ai.nodemode.formskills

import android.content.Context
import org.json.JSONObject
import java.io.File
import java.util.concurrent.TimeUnit

class FormSlot(private val context: Context) {
    private val program = File(context.applicationInfo.nativeLibraryDir, "libformslot.so")

    fun status(): JSONObject {
        if (!program.isFile) return JSONObject().put("available", false).put("message", "FormSlot is not in this build.")
        val data = File(context.filesDir, "formslot").apply { mkdirs() }
        val builder = ProcessBuilder(program.absolutePath, "mcp").directory(data)
        builder.environment().apply {
            put("HOME", data.absolutePath)
            put("XDG_DATA_HOME", data.absolutePath)
            put("TMPDIR", context.cacheDir.absolutePath)
        }
        val process = builder.start()
        val drain = Thread { process.errorStream.bufferedReader().readText() }.apply { start() }
        val requests = listOf(
            JSONObject().put("jsonrpc", "2.0").put("id", 1).put("method", "initialize").put("params", JSONObject()
                .put("protocolVersion", "2025-06-18").put("capabilities", JSONObject())
                .put("clientInfo", JSONObject().put("name", "formskills-android").put("version", BuildConfig.VERSION_NAME))),
            JSONObject().put("jsonrpc", "2.0").put("method", "notifications/initialized"),
            JSONObject().put("jsonrpc", "2.0").put("id", 2).put("method", "tools/list"),
        )
        process.outputStream.bufferedWriter().use { w -> requests.forEach { w.write(it.toString()); w.newLine() } }
        val lines = process.inputStream.bufferedReader().readLines()
        if (!process.waitFor(30, TimeUnit.SECONDS)) process.destroy()
        drain.join(2000)
        val answers = lines.mapNotNull { runCatching { JSONObject(it) }.getOrNull() }
        val server = answers.firstOrNull { it.optInt("id") == 1 }?.optJSONObject("result")?.optJSONObject("serverInfo")
        val tools = answers.firstOrNull { it.optInt("id") == 2 }?.optJSONObject("result")?.optJSONArray("tools")
        if (server == null || tools == null) return JSONObject().put("available", false).put("message", "FormSlot did not answer over MCP.")
        val version = server.optString("version")
        return JSONObject().put("available", true).put("version", version).put("tools", tools.length())
            .put("message", "FormSlot $version answers over MCP on stdio with ${tools.length()} tools. It is GPL-3.0 software shipped as its own program; source: https://github.com/nodemode-dev/formslot")
    }
}
