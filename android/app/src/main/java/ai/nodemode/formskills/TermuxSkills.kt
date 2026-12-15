package ai.nodemode.formskills

import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.os.IBinder
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.security.MessageDigest
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.zip.ZipInputStream

class TermuxResults : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val id = intent?.getIntExtra(TermuxSkills.RESULT_ID, -1) ?: -1
        val bundle: Bundle? = intent?.getBundleExtra("result")
        TermuxSkills.deliver(id, TermuxSkills.Ran(
            bundle?.getString("stdout") ?: "",
            bundle?.getString("stderr") ?: "",
            bundle?.getInt("exitCode", -1) ?: -1,
            bundle?.getInt("err", -1) ?: -1,
            bundle?.getString("errmsg") ?: "",
        ))
        stopSelf(startId)
        return START_NOT_STICKY
    }
}

class TermuxSkills(private val context: Context) {
    data class Ran(val stdout: String, val stderr: String, val exit: Int, val err: Int, val errmsg: String)
    data class Shipped(val path: String, val bytes: ByteArray, val runnable: Boolean)

    companion object {
        const val PACKAGE = "com.termux"
        const val SERVICE = "com.termux.app.RunCommandService"
        const val ACTION = "com.termux.RUN_COMMAND"
        const val PERMISSION = "com.termux.permission.RUN_COMMAND"
        const val PREFIX = "/data/data/com.termux/files/usr"
        const val HOME = "/data/data/com.termux/files/home"
        const val RESULT_ID = "ai.nodemode.formskills.TERMUX_RUN"
        private const val CHUNK = 300_000
        private const val WAIT_SECONDS = 90L
        val AGENT_DIRS = linkedMapOf("claude" to ".claude/skills", "codex" to ".agents/skills", "grok" to ".grok/skills")
        val AGENT_LABELS = mapOf("claude" to "Claude Code", "codex" to "Codex", "grok" to "Grok Build", "cursor" to "Cursor")
        val PROGRAMS = linkedMapOf("claude-code" to "claude", "codex" to "codex", "opencode" to "opencode", "grok-build" to "grok")
        private val SCRIPT_ENDINGS = listOf(".py", ".sh", ".bash", ".zsh", ".js", ".mjs", ".ts", ".ps1", ".bat", ".cmd", ".rb", ".pl")
        private val ids = AtomicInteger((System.currentTimeMillis() % 100_000).toInt())
        private val waiting = ConcurrentHashMap<Int, Pair<CountDownLatch, Array<Ran?>>>()

        fun deliver(id: Int, ran: Ran) {
            val slot = waiting[id] ?: return
            slot.second[0] = ran
            slot.first.countDown()
        }
    }

    private val records = File(context.filesDir, "formskills/termux-installed.json")

    fun present(): Boolean = runCatching { context.packageManager.getPackageInfo(PACKAGE, 0) }.isSuccess

    fun permitted(): Boolean = context.checkSelfPermission(PERMISSION) == PackageManager.PERMISSION_GRANTED

    fun steps(): String = when {
        !present() -> "Install Termux (from F-Droid or GitHub), then come back. Agents and skills on Android live in Termux."
        !permitted() -> "Two steps, once: in Android's settings for FormSkills, Permissions, allow \"Run commands in Termux environment\"; and in Termux run: echo allow-external-apps=true >> ~/.termux/termux.properties, then restart Termux."
        else -> ""
    }

    private fun ready() {
        val why = steps()
        if (why.isNotEmpty()) throw IllegalStateException(why)
    }

    fun run(script: String): Ran {
        ready()
        val id = ids.incrementAndGet()
        val latch = CountDownLatch(1)
        val box = arrayOfNulls<Ran>(1)
        waiting[id] = latch to box
        try {
            val back = Intent(context, TermuxResults::class.java).putExtra(RESULT_ID, id)
            val pending = PendingIntent.getService(context, id, back, PendingIntent.FLAG_ONE_SHOT or PendingIntent.FLAG_MUTABLE)
            val intent = Intent(ACTION).setClassName(PACKAGE, SERVICE)
                .putExtra("com.termux.RUN_COMMAND_PATH", "$PREFIX/bin/sh")
                .putExtra("com.termux.RUN_COMMAND_STDIN", script)
                .putExtra("com.termux.RUN_COMMAND_WORKDIR", HOME)
                .putExtra("com.termux.RUN_COMMAND_BACKGROUND", true)
                .putExtra("com.termux.RUN_COMMAND_PENDING_INTENT", pending)
            context.startService(intent)
            if (!latch.await(WAIT_SECONDS, TimeUnit.SECONDS)) {
                throw IllegalStateException("Termux did not answer. Check that ~/.termux/termux.properties holds allow-external-apps=true and that Termux was restarted after.")
            }
            val ran = box[0]!!
            if (ran.err > 0 && ran.errmsg.isNotBlank()) throw IllegalStateException("Termux refused: ${ran.errmsg.take(400)}")
            return ran
        } finally {
            waiting.remove(id)
        }
    }

    fun start(id: String, folder: String?): String {
        ready()
        val program = PROGRAMS[id] ?: throw IllegalArgumentException("$id does not run in Termux")
        val dir = inside(folder) ?: HOME
        val found = run("command -v ${quote(program)} || true\n").stdout.trim()
        if (found.isEmpty()) throw IllegalStateException("$program is not installed in Termux; install it there first, then try again.")
        val intent = Intent(ACTION).setClassName(PACKAGE, SERVICE)
            .putExtra("com.termux.RUN_COMMAND_PATH", found)
            .putExtra("com.termux.RUN_COMMAND_WORKDIR", dir)
            .putExtra("com.termux.RUN_COMMAND_BACKGROUND", false)
            .putExtra("com.termux.RUN_COMMAND_SESSION_ACTION", "0")
        context.startService(intent)
        return "Started $program in Termux, in $dir."
    }

    fun agents(): Map<String, String> {
        if (steps().isNotEmpty()) return emptyMap()
        val script = PROGRAMS.values.joinToString("") { "printf '%s=%s\\n' ${quote(it)} \"$(command -v ${quote(it)} || true)\"\n" }
        return run(script).stdout.lines().mapNotNull { line -> line.split('=', limit = 2).takeIf { it.size == 2 && it[1].isNotBlank() }?.let { it[0] to it[1] } }.toMap()
    }

    private fun quote(text: String): String = "'" + text.replace("'", "'\\''") + "'"

    private fun inside(folder: String?): String? {
        val raw = folder?.trim().orEmpty()
        if (raw.isEmpty()) return null
        val path = when {
            raw == "~" -> HOME
            raw.startsWith("~/") -> HOME + raw.substring(1)
            raw.startsWith("/") -> raw
            else -> "$HOME/$raw"
        }
        val clean = File(path).normalize().path
        if (clean != HOME && !clean.startsWith("$HOME/")) throw IllegalArgumentException("$raw is outside Termux's home folder; on Android, projects live in Termux's home ($HOME)")
        return clean
    }

    private fun root(agent: String, project: String?): String {
        val sub = AGENT_DIRS[agent] ?: throw IllegalArgumentException(if (agent == "cursor") "Cursor does not run on Android" else "there is no agent $agent here")
        return "${inside(project) ?: HOME}/$sub"
    }

    private fun describe(agent: String, project: String?): String {
        val label = AGENT_LABELS[agent] ?: agent
        val dir = inside(project)
        return if (dir == null || dir == HOME) "$label in Termux, for you" else "$label in Termux, in $dir"
    }

    private fun hex(bytes: ByteArray): String = MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

    private fun load(): JSONArray = runCatching { JSONArray(records.readText()) }.getOrElse { JSONArray() }

    private fun save(list: JSONArray) {
        records.parentFile?.mkdirs()
        val part = File(records.path + ".part")
        part.writeText(list.toString(2))
        if (!part.renameTo(records)) throw IllegalStateException("could not keep ${records.path}")
    }

    private fun same(r: JSONObject, agent: String, project: String?, folder: String): Boolean {
        val t = r.getJSONObject("target")
        return t.getString("agent") == agent && t.optString("project", "") == (project ?: "") && r.getString("folder") == folder
    }

    private fun unzip(zip: File): Map<String, List<Shipped>> {
        val out = linkedMapOf<String, MutableList<Shipped>>()
        ZipInputStream(zip.inputStream()).use { input ->
            while (true) {
                val entry = input.nextEntry ?: break
                if (entry.isDirectory) continue
                val name = entry.name
                if (name.startsWith("/") || name.split('/').any { it == ".." || it.isEmpty() } || name.contains('\'') || name.contains('\n')) {
                    throw IllegalArgumentException("$name is not a path FormSkills will write")
                }
                val folder = name.substringBefore('/')
                val rel = name.substringAfter('/')
                val bytes = input.readBytes()
                out.getOrPut(folder) { mutableListOf() }.add(Shipped(rel, bytes, SCRIPT_ENDINGS.any { rel.lowercase().endsWith(it) }))
            }
        }
        return out
    }

    private fun digests(paths: List<String>): Map<String, Map<String, String>?> {
        if (paths.isEmpty()) return emptyMap()
        val script = StringBuilder()
        for (p in paths) {
            script.append("printf '== %s\\n' ${quote(p)}\n")
            script.append("if [ -L ${quote(p)} ]; then echo link; elif [ -d ${quote(p)} ]; then (cd ${quote(p)} && find . -type f ! -name '*.pyc' ! -path '*/__pycache__/*' ! -name .DS_Store -exec sha256sum {} +); else echo gone; fi\n")
        }
        val found = linkedMapOf<String, MutableMap<String, String>?>()
        var current: String? = null
        for (line in run(script.toString()).stdout.lines()) {
            when {
                line.startsWith("== ") -> { current = line.substring(3); found[current!!] = mutableMapOf() }
                current == null -> {}
                line == "gone" -> found[current!!] = null
                line == "link" -> found[current!!] = mutableMapOf("\u0000link" to "")
                line.length > 66 -> found[current!!]?.put(line.substring(66).removePrefix("./"), line.substring(0, 64))
            }
        }
        return found
    }

    private fun changedFiles(record: JSONObject, now: Map<String, String>): List<String> {
        val was = record.getJSONObject("digests")
        val keys = was.keys().asSequence().toSet()
        val out = now.filter { (p, d) -> was.optString(p, "") != d }.keys.toMutableSet()
        out.addAll(keys.filter { it !in now })
        return out.sorted()
    }

    private fun write(rootPath: String, folder: String, files: List<Shipped>) {
        val dest = "$rootPath/$folder"
        val part = "$rootPath/.$folder.formskills-part"
        val old = "$rootPath/.$folder.formskills-old"
        val batches = mutableListOf(StringBuilder("set -e\nmkdir -p ${quote(rootPath)}\nrm -rf ${quote(part)}\nmkdir -p ${quote(part)}\n"))
        for (f in files) {
            val target = "$part/${f.path}"
            val text = Base64.encodeToString(f.bytes, Base64.DEFAULT)
            var at = 0
            var first = true
            do {
                val piece = text.substring(at, minOf(text.length, at + CHUNK))
                at += piece.length
                if (batches.last().length + piece.length > CHUNK) batches.add(StringBuilder("set -e\n"))
                val mode = if (first) ">" else ">>"
                batches.last().append("mkdir -p \"$(dirname ${quote(target)})\"\nbase64 -d $mode ${quote(target)} <<'FORMSKILLS_END'\n").append(piece).append("\nFORMSKILLS_END\n")
                first = false
            } while (at < text.length)
            if (f.runnable) batches.last().append("chmod 755 ${quote(target)}\n")
        }
        batches.last().append("rm -rf ${quote(old)}\nif [ -e ${quote(dest)} ]; then mv ${quote(dest)} ${quote(old)}; fi\nmv ${quote(part)} ${quote(dest)}\nrm -rf ${quote(old)}\necho placed\n")
        for (b in batches) {
            val ran = run(b.toString())
            if (ran.exit != 0) {
                runCatching { run("rm -rf ${quote(part)}\n") }
                throw IllegalStateException("Termux could not write $folder: ${ran.stderr.ifBlank { ran.stdout }.take(400)}")
            }
        }
    }

    fun install(zip: File, origin: JSONObject, agents: List<String>, project: String?, force: Boolean): JSONArray {
        val sets = unzip(zip)
        val outcomes = JSONArray()
        synchronized(this) {
            val list = load()
            for (agent in agents) {
                val rootPath = runCatching { root(agent, project) }.getOrElse { e ->
                    sets.keys.forEach { outcomes.put(JSONObject().put("folder", it).put("where", AGENT_LABELS[agent] ?: agent).put("path", JSONObject.NULL).put("error", e.message)) }
                    null
                } ?: continue
                val projectKey = inside(project)?.takeIf { it != HOME }
                val now = digests(sets.keys.map { "$rootPath/$it" })
                for ((folder, files) in sets) {
                    val where = describe(agent, projectKey)
                    val dest = "$rootPath/$folder"
                    val error = runCatching {
                        if (!folder.matches(Regex("[A-Za-z0-9._+-]{1,64}")) || folder.startsWith(".")) throw IllegalArgumentException("$folder is not a folder name FormSkills will write")
                        val at = (0 until list.length()).firstOrNull { same(list.getJSONObject(it), agent, projectKey, folder) }
                        val there = now[dest]
                        if (there != null && there.containsKey("\u0000link")) throw IllegalStateException("$dest is a link FormSkills did not make; it is left alone")
                        if (there != null && at == null) throw IllegalStateException("$dest is already there and FormSkills did not install it; it is left alone")
                        if (at != null && there != null && !force) {
                            val rec = list.getJSONObject(at)
                            val was = rec.getJSONObject("origin").getString("app")
                            if (was != origin.getString("app")) throw IllegalStateException("$dest holds $folder installed from $was; install again with force to replace it")
                            val changed = changedFiles(rec, there)
                            if (changed.isNotEmpty()) throw IllegalStateException("$dest was changed since FormSkills installed it (${changed.joinToString(", ")}); install again with force to replace your changes")
                        }
                        write(rootPath, folder, files)
                        val record = JSONObject()
                            .put("target", JSONObject().put("agent", agent).put("project", projectKey ?: JSONObject.NULL))
                            .put("folder", folder)
                            .put("origin", origin)
                            .put("digests", JSONObject(files.associate { it.path to hex(it.bytes) }))
                            .put("installed", System.currentTimeMillis() / 1000)
                        if (at != null) list.put(at, record) else list.put(record)
                        save(list)
                    }.exceptionOrNull()?.message
                    outcomes.put(JSONObject().put("folder", folder).put("where", where).put("path", if (error == null) dest else JSONObject.NULL).put("error", error ?: JSONObject.NULL))
                }
            }
        }
        return outcomes
    }

    fun installed(): JSONArray {
        val list = load()
        val out = JSONArray()
        if (list.length() == 0) return out
        val paths = (0 until list.length()).map { list.getJSONObject(it) }.map { root(it.getJSONObject("target").getString("agent"), it.getJSONObject("target").optString("project", "").ifBlank { null }) + "/" + it.getString("folder") }
        val now = runCatching { digests(paths) }.getOrNull()
        for (i in 0 until list.length()) {
            val r = JSONObject(list.getJSONObject(i).toString())
            val t = r.getJSONObject("target")
            val there = now?.get(paths[i])
            val changed = if (there == null) emptyList() else changedFiles(r, there)
            val state = when {
                now == null -> "missing"
                there == null -> "missing"
                changed.isNotEmpty() -> "modified"
                else -> "ok"
            }
            r.put("path", paths[i]).put("where", describe(t.getString("agent"), t.optString("project", "").ifBlank { null }))
                .put("state", state).put("changed", JSONArray(changed)).put("update", JSONObject.NULL)
            out.put(r)
        }
        return out
    }

    fun record(agent: String, project: String?, folder: String): JSONObject? {
        val list = load()
        val key = inside(project)?.takeIf { it != HOME }
        return (0 until list.length()).map { list.getJSONObject(it) }.firstOrNull { same(it, agent, key, folder) }
    }

    fun remove(agent: String, project: String?, folder: String, force: Boolean) {
        synchronized(this) {
            val list = load()
            val key = inside(project)?.takeIf { it != HOME }
            val at = (0 until list.length()).firstOrNull { same(list.getJSONObject(it), agent, key, folder) }
                ?: throw IllegalStateException("FormSkills did not install $folder for ${describe(agent, key)}; nothing was removed")
            val dest = "${root(agent, key)}/$folder"
            val there = digests(listOf(dest))[dest]
            if (there != null && there.containsKey("\u0000link")) throw IllegalStateException("$dest is now a link; it is left alone")
            if (there != null && !force) {
                val changed = changedFiles(list.getJSONObject(at), there)
                if (changed.isNotEmpty()) throw IllegalStateException("$dest was changed since FormSkills installed it (${changed.joinToString(", ")}); remove it with force to delete your changes too")
            }
            if (there != null) {
                val ran = run("rm -rf ${quote(dest)}\n")
                if (ran.exit != 0) throw IllegalStateException("Termux could not remove $dest: ${ran.stderr.take(400)}")
            }
            list.remove(at)
            save(list)
        }
    }
}
