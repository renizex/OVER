package com.renizex.over

import com.intellij.lexer.Lexer
import com.intellij.openapi.editor.DefaultLanguageHighlighterColors
import com.intellij.openapi.editor.HighlighterColors
import com.intellij.openapi.editor.colors.TextAttributesKey
import com.intellij.openapi.fileTypes.SyntaxHighlighterBase
import com.intellij.psi.tree.IElementType

class OverSyntaxHighlighter : SyntaxHighlighterBase() {

    companion object {
        val COMMENT = TextAttributesKey.createTextAttributesKey(
            "OVER_COMMENT",
            DefaultLanguageHighlighterColors.LINE_COMMENT
        )
        val KEYWORD = TextAttributesKey.createTextAttributesKey(
            "OVER_KEYWORD",
            DefaultLanguageHighlighterColors.KEYWORD
        )

        val IDENTIFIER = TextAttributesKey.createTextAttributesKey(
            "OVER_IDENTIFIER",
            DefaultLanguageHighlighterColors.IDENTIFIER
        )

        val NUMBER = TextAttributesKey.createTextAttributesKey(
            "OVER_NUMBER",
            DefaultLanguageHighlighterColors.NUMBER
        )
        val STRING = TextAttributesKey.createTextAttributesKey(
            "OVER_STRING",
            DefaultLanguageHighlighterColors.STRING
        )
        val PARENTHESES = TextAttributesKey.createTextAttributesKey(
            "OVER_PARENTHESES",
            DefaultLanguageHighlighterColors.PARENTHESES
        )

        val BRACES = TextAttributesKey.createTextAttributesKey(
            "OVER_BRACES",
            DefaultLanguageHighlighterColors.BRACES
        )

        val BRACKETS = TextAttributesKey.createTextAttributesKey(
            "OVER_BRACKETS",
            DefaultLanguageHighlighterColors.BRACKETS
        )

        val COMMA = TextAttributesKey.createTextAttributesKey(
            "OVER_COMMA",
            DefaultLanguageHighlighterColors.COMMA
        )

        val DOT = TextAttributesKey.createTextAttributesKey(
            "OVER_DOT",
            DefaultLanguageHighlighterColors.DOT
        )
        val BAD_CHARACTER = TextAttributesKey.createTextAttributesKey(
            "OVER_BAD_CHARACTER",
            HighlighterColors.BAD_CHARACTER
        )
    }

    override fun getHighlightingLexer(): Lexer = OverLexer()

    override fun getTokenHighlights(tokenType: IElementType): Array<TextAttributesKey> {
        return when (tokenType) {
            OverTokenTypes.COMMENT -> pack(COMMENT)
            OverTokenTypes.KEYWORD -> pack(KEYWORD)
            OverTokenTypes.IDENTIFIER -> pack(IDENTIFIER)
            OverTokenTypes.NUMBER -> pack(NUMBER)
            OverTokenTypes.STRING -> pack(STRING)
            OverTokenTypes.PARENTHESES -> pack(PARENTHESES)
            OverTokenTypes.BRACES -> pack(BRACES)
            OverTokenTypes.BRACKETS -> pack(BRACKETS)
            OverTokenTypes.COMMA -> pack(COMMA)
            OverTokenTypes.DOT -> pack(DOT)
            OverTokenTypes.BAD_CHARACTER -> pack(BAD_CHARACTER)
            else -> emptyArray()
        }
    }
}