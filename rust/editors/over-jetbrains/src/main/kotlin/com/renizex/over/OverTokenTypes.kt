package com.renizex.over

import com.intellij.psi.tree.IElementType

object OverTokenTypes {
    val COMMENT = IElementType("COMMENT", OverLanguage)
    val PARENTHESES = IElementType("PARENTHESES", OverLanguage)
    val BRACES = IElementType("BRACES", OverLanguage)
    val BRACKETS = IElementType("BRACKETS", OverLanguage)
    val COMMA = IElementType("COMMA", OverLanguage)
    val DOT = IElementType("DOT", OverLanguage)
    val KEYWORD = IElementType("KEYWORD", OverLanguage)
    val KEYWORDS = setOf(
        "if",
        "while",
        "loop",
        "break",
        "function",
        "continue",
        "class",
        "return",
        "in",
        "for",
    )
    val IDENTIFIER = IElementType("IDENTIFIER", OverLanguage)
    val NUMBER = IElementType("NUMBER", OverLanguage)
    val STRING = IElementType("STRING", OverLanguage)
    val OPERATOR = IElementType("OPERATOR", OverLanguage)
    val BAD_CHARACTER = IElementType("BAD_CHARACTER", OverLanguage)
    val WHITE_SPACE = IElementType("WHITE_SPACE", OverLanguage)
}