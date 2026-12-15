package ai.nodemode.formportal

import android.app.Application

class FormportalApp : Application() {
    val engine: Engine by lazy { Engine(this) }
}
