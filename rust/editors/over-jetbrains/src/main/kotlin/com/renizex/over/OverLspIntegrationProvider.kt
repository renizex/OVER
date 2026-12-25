
package com.renizex.over

import com.intellij.execution.configurations.GeneralCommandLine
import com.intellij.openapi.project.Project
import com.intellij.openapi.vfs.VirtualFile
import com.intellij.platform.lsp.api.LspIntegrationProvider
import com.intellij.platform.lsp.api.ProjectWideLspClientDescriptor

class OverLspIntegrationProvider : LspIntegrationProvider {

    override fun fileOpened(
        project: Project,
        file: VirtualFile,
        clientStarter: LspIntegrationProvider.LspClientStarter
    ) {
        if (file.extension == "over") {
            clientStarter.ensureClientStarted(
                OverLspClientDescriptor(project)
            )
        }
    }
}

private class OverLspClientDescriptor(
    project: Project
) : ProjectWideLspClientDescriptor(project, "OVER") {

    override fun isSupportedFile(file: VirtualFile): Boolean {
        return file.extension == "over"
    }

    override fun createCommandLine(): GeneralCommandLine {
        val overRoot = project.basePath
            ?: error("Cannot determine OVER project root")

        val serverPath = java.nio.file.Paths.get(
            overRoot,
            "rust",
            "over-lsp",
            "target",
            "release",
            "over-lsp"
        )

        require(java.nio.file.Files.isExecutable(serverPath)) {
            "OVER LSP executable not found: $serverPath"
        }

        return GeneralCommandLine(serverPath.toString())
    }
}