package ai.nodemode.formskills

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.io.File
import java.util.concurrent.TimeUnit

class Engine(private val context: Context) {
    class Failed(message: String) : Exception(message)

    private val app get() = context.applicationContext as FormskillsApp
    private val cliPath = File(context.applicationInfo.nativeLibraryDir, "libformskills_cli.so")
    private val home = File(context.filesDir, "formskills")
    private val downloads = File(context.cacheDir, "downloads")
    private val keys = Keys(context)
    private val slot = FormSlot(context)

    private fun cli(args: List<String>, stdin: String? = null, extra: Map<String, String> = emptyMap(), anyExit: Boolean = false): String {
        home.mkdirs()
        downloads.mkdirs()
        val builder = ProcessBuilder(listOf(cliPath.absolutePath) + args).directory(context.filesDir)
        builder.environment().apply {
            put("HOME", context.filesDir.absolutePath)
            put("FORMSKILLS_HOME", home.absolutePath)
            put("FORMSKILLS_DOWNLOADS", downloads.absolutePath)
            put("FORMPORTAL_ROOT", File(context.filesDir, "formportal").absolutePath)
            put("TMPDIR", context.cacheDir.absolutePath)
            putAll(extra)
        }
        val process = builder.start()
        val errors = StringBuilder()
        val drain = Thread { errors.append(process.errorStream.bufferedReader().readText()) }.apply { start() }
        process.outputStream.use { out -> stdin?.let { out.write(it.toByteArray(Charsets.UTF_8)) } }
        val text = process.inputStream.bufferedReader().readText()
        if (!process.waitFor(10, TimeUnit.MINUTES)) {
            process.destroy()
            throw Failed("the engine did not finish in time")
        }
        drain.join()
        if (process.exitValue() != 0 && !(anyExit && text.isNotBlank())) {
            throw Failed(errors.toString().trim().removePrefix("formskills: ").ifBlank { "the engine stopped with ${process.exitValue()}" })
        }
        return text
    }

    private fun json(args: List<String>, stdin: String? = null, extra: Map<String, String> = emptyMap(), anyExit: Boolean = false): Any =
        JSONTokener(cli(args, stdin, extra, anyExit)).nextValue()

    private fun obj(args: List<String>, stdin: String? = null, extra: Map<String, String> = emptyMap(), anyExit: Boolean = false): JSONObject =
        json(args, stdin, extra, anyExit) as JSONObject

    private fun text(args: List<String>, path: String): JSONObject = try {
        val body = cli(args)
        JSONObject().put("path", path).put("bytes", body.toByteArray().size).put("text", body).put("note", JSONObject.NULL)
    } catch (e: Failed) {
        JSONObject().put("path", path).put("bytes", 0).put("text", JSONObject.NULL).put("note", e.message)
    }

    private fun keyFor(provider: String): Map<String, String> {
        val list = obj(listOf("providers")).getJSONObject("providers")
        val id = provider.ifBlank { list.getString("active") }
        val entries = list.getJSONArray("list")
        val ref = (0 until entries.length()).map { entries.getJSONObject(it) }.firstOrNull { it.getString("id") == id }?.getString("key_ref") ?: return emptyMap()
        val key = keys.get(ref) ?: return emptyMap()
        return mapOf("FORMSKILLS_PROVIDER_KEY" to key, "FORMSKILLS_PROVIDER_KEY_REF" to ref)
    }

    private fun providers(): JSONObject {
        val shown = obj(listOf("providers"))
        val list = shown.getJSONObject("providers").getJSONArray("list")
        val flags = JSONObject()
        for (i in 0 until list.length()) {
            val p = list.getJSONObject(i)
            flags.put(p.getString("id"), keys.has(p.getString("key_ref")))
        }
        return shown.put("keys", flags)
    }

    private fun saved(answer: JSONObject): JSONObject {
        val file = File(answer.getString("path"))
        val label = Files.publish(context, file) ?: throw Failed("${file.name} could not be saved to Downloads")
        return answer.put("path", label).put("name", file.name)
    }

    private fun origin(appId: String, copy: Boolean): JSONObject {
        if (appId == "yours") return JSONObject().put("kind", "own").put("app", appId).put("version", "")
        if (copy) return JSONObject().put("kind", "copy").put("app", appId).put("version", "")
        val source = obj(listOf("skills", appId)).getJSONArray("apps").getJSONObject(0).getJSONObject("source")
        val kind = if (source.getString("kind") == "dev") "checkout" else "release"
        return JSONObject().put("kind", kind).put("app", appId).put("version", source.optString("version", ""))
    }

    private fun pack(appId: String, skill: String?, copy: Boolean): File {
        val into = File(context.cacheDir, "install-${System.nanoTime()}").apply { mkdirs() }
        val made = if (appId == "yours" || copy) obj(listOf("edit", "download", appId, skill ?: throw Failed("choose one skill to install from your copies"), "--to", into.path))
            else obj(listOf("download", appId) + listOfNotNull(skill) + listOf("--to", into.path))
        return File(made.getString("path"))
    }

    private fun installFrom(appId: String, skill: String?, copy: Boolean, agents: List<String>, project: String?, force: Boolean): JSONArray {
        val zip = pack(appId, skill, copy)
        try {
            return app.termux.install(zip, origin(appId, copy), agents, project, force)
        } finally {
            zip.parentFile?.deleteRecursively()
        }
    }

    private fun installed(): JSONArray {
        val list = app.termux.installed()
        val sources = mutableMapOf<String, JSONObject?>()
        for (i in 0 until list.length()) {
            val r = list.getJSONObject(i)
            val o = r.getJSONObject("origin")
            if (o.getString("kind") != "release") continue
            val source = sources.getOrPut(o.getString("app")) { runCatching { obj(listOf("skills", o.getString("app"))).getJSONArray("apps").getJSONObject(0).getJSONObject("source") }.getOrNull() } ?: continue
            val version = source.optString("version", "")
            if (version.isNotEmpty() && version != o.getString("version")) r.put(if (source.optBoolean("pinned")) "behind" else "update", version)
        }
        return list
    }

    private fun agents(): JSONArray {
        val known = obj(listOf("agents")).getJSONArray("agents")
        val state = app.termux.probe()
        val steps = if (state.ready()) "" else (listOf(state.note) + Termux.STEPS).filter { it.isNotBlank() }.joinToString(" ")
        val out = JSONArray()
        for (i in 0 until known.length()) {
            val a = known.getJSONObject(i)
            val id = a.getString("id")
            val agent = Termux.AGENTS.firstOrNull { it.id == id }
            when {
                id == "ollama" -> out.put(a)
                agent != null -> {
                    val found = state.found.any { it.id == id }
                    out.put(JSONObject().put("id", id).put("label", agent.label).put("found", found)
                        .put("program", if (found) agent.program else JSONObject.NULL).put("how", if (found) "termux" else "")
                        .put("hint", steps.ifBlank { "Install ${agent.label} inside Termux (its own install steps, run in Termux), then choose Find Agents Again." }))
                }
            }
        }
        return out
    }

    fun handle(cmd: String, a: JSONObject): Any? {
        fun s(key: String) = a.optString(key, "").let { if (a.isNull(key)) "" else it }
        fun opt(key: String) = s(key).ifBlank { null }
        return when (cmd) {
            "app_ready" -> null
            "library" -> json(listOf("skills"))
            "refresh" -> json(listOf("fetch"))
            "refresh_app" -> { cli(listOf("fetch", s("app"))); json(listOf("skills")) }
            "pin" -> { cli(listOf("pin", s("app"), opt("version") ?: "latest")); json(listOf("skills")) }
            "read_file" -> text(listOf("read", s("app"), s("path")), s("path"))
            "download" -> saved(obj(listOf("download", s("app")) + listOfNotNull(opt("skill"))))
            "edits" -> obj(listOf("edits")).get("edits")
            "edit_start" -> json(listOf("edit", "start", s("app"), s("skill")))
            "edit_read" -> text(listOf("edit", "read", s("app"), s("skill"), s("path")), s("path"))
            "edit_write" -> json(listOf("edit", "write", s("app"), s("skill"), s("path"), "-"), s("text"))
            "edit_seen" -> json(listOf("edit", "seen", s("app"), s("skill")))
            "edit_discard" -> json(listOf("edit", "discard", s("app"), s("skill")))
            "edit_download" -> saved(obj(listOf("edit", "download", s("app"), s("skill"))))
            "edit_check" -> obj(if (s("app") == "yours") listOf("check", "yours", s("skill")) else listOf("check", s("app"), s("skill"), "--edit"), anyExit = true).getJSONArray("skills").get(0)
            "check_skill" -> obj(listOf("check", s("app"), s("skill")), anyExit = true).getJSONArray("skills").get(0)
            "own_list" -> obj(listOf("own")).get("skills")
            "own_new" -> obj(listOf("new", s("name")) + s("description").split(Regex("\\s+")).filter { it.isNotBlank() }).get("created")
            "search" -> obj(listOf("search") + s("query").split(Regex("\\s+")).filter { it.isNotBlank() }).get("hits")
            "extensions_list" -> json(listOf("extensions", "list"))
            "extensions_stamp" -> obj(listOf("extensions", "stamp")).get("stamp")
            "extension_requests" -> json(listOf("extensions", "requests"))
            "notices" -> context.assets.open("notices/THIRD-PARTY-NOTICES.txt").bufferedReader().readText()
            "providers_get" -> providers()
            "providers_set" -> { cli(listOf("providers", "set", "-"), JSONObject().put("providers", a.get("providersValue")).put("assistant", a.get("assistant")).toString()); providers() }
            "provider_key_set" -> {
                val list = obj(listOf("providers")).getJSONObject("providers").getJSONArray("list")
                val ref = (0 until list.length()).map { list.getJSONObject(it) }.firstOrNull { it.getString("id") == s("id") }?.getString("key_ref") ?: throw Failed("there is no provider ${s("id")}")
                keys.set(ref, s("key").trim())
                providers()
            }
            "provider_models" -> obj(listOf("providers", "models", s("id")), extra = keyFor(s("id"))).get("models")
            "assistant_send" -> json(listOf("assistant", "send"), a.toString(), keyFor(s("provider")))
            "agents_detect" -> agents()
            "agent_start" -> app.termux.start(s("id"))
            "termux_status" -> JSONObject().put("present", app.termux.present()).put("permitted", app.termux.permitted()).put("steps", app.termux.steps())
            "install_skills" -> {
                val agentList = a.optJSONArray("agents") ?: JSONArray()
                installFrom(s("app"), opt("skill"), a.optBoolean("copy"), (0 until agentList.length()).map { agentList.getString(it) }, opt("project"), a.optBoolean("force"))
            }
            "installed" -> installed()
            "install_update" -> {
                val r = app.termux.record(s("agent"), opt("project"), s("skill")) ?: throw Failed("FormSkills did not install ${s("skill")} there")
                val o = r.getJSONObject("origin")
                val outcome = installFrom(o.getString("app"), s("skill"), o.getString("kind") == "copy", listOf(s("agent")), opt("project"), false).getJSONObject(0)
                if (!outcome.isNull("error")) throw Failed(outcome.getString("error"))
                outcome
            }
            "install_remove" -> { app.termux.remove(s("agent"), opt("project"), s("skill"), a.optBoolean("force")); null }
            "formslot_status" -> slot.status()
            else -> throw Failed("$cmd is not available on Android")
        }
    }
}
