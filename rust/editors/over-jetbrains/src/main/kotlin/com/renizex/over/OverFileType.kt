package com.renizex.over
import com.intellij.openapi.util.IconLoader
import com.intellij.openapi.fileTypes.LanguageFileType
import javax.swing.Icon

object OverFileType : LanguageFileType(OverLanguage) {

    override fun getName() = "OVER"

    override fun getDescription() = "OVER source file"

    override fun getDefaultExtension() = "over"

    override fun getIcon(): Icon = IconLoader.getIcon(
        "/icons/over.png",
        OverFileType::class.java
    )
}