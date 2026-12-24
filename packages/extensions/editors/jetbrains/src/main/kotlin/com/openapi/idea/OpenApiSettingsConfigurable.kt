package com.openapi.idea

import com.intellij.openapi.options.Configurable
import com.intellij.openapi.options.ConfigurationException
import com.intellij.openapi.ui.TextFieldWithBrowseButton
import com.intellij.ui.components.JBLabel
import com.intellij.util.ui.FormBuilder
import java.awt.BorderLayout
import javax.swing.JComponent
import javax.swing.JPanel

class OpenApiSettingsConfigurable : Configurable {
    private val cliPathField = TextFieldWithBrowseButton().apply {
        text = OpenApiSettings.cliPath
    }
    private var panel: JPanel? = null

    override fun getDisplayName() = "open.api"

    override fun createComponent(): JComponent {
        val form = FormBuilder.createFormBuilder()
            .addLabeledComponent(JBLabel("open-api CLI path:"), cliPathField)
            .addComponentFillVertically(JPanel(), 0)
            .panel
        panel = JPanel(BorderLayout()).apply { add(form, BorderLayout.NORTH) }
        return panel!!
    }

    override fun isModified(): Boolean = cliPathField.text != OpenApiSettings.cliPath

    @Throws(ConfigurationException::class)
    override fun apply() {
        OpenApiSettings.cliPath = cliPathField.text.trim().ifEmpty { "open-api" }
    }

    override fun reset() {
        cliPathField.text = OpenApiSettings.cliPath
    }

    override fun disposeUIResources() {
        panel = null
    }
}
