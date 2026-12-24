package com.openapi.idea

import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.components.PersistentStateComponent
import com.intellij.openapi.components.State
import com.intellij.openapi.components.Storage

@State(name = "OpenApiSettings", storages = [Storage("open-api.xml")])
class OpenApiSettings : PersistentStateComponent<OpenApiSettings> {
    var cliPath: String = "open-api"

    override fun getState(): OpenApiSettings = this
    override fun loadState(state: OpenApiSettings) {
        cliPath = state.cliPath
    }

    companion object {
        val instance: OpenApiSettings
            get() = ApplicationManager.getApplication().getService(OpenApiSettings::class.java)

        var cliPath: String
            get() = instance.cliPath
            set(value) {
                instance.cliPath = value
            }
    }
}
