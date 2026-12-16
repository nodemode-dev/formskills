package ai.nodemode.formskills

import android.app.Application

class FormskillsApp : Application() {
    val engine: Engine by lazy { Engine(this) }
    val termux: TermuxSkills by lazy { TermuxSkills(this) }
}
