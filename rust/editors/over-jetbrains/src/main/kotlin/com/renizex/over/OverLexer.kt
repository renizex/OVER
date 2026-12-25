package com.renizex.over
import com.intellij.lexer.Lexer
import com.intellij.psi.tree.IElementType
import com.intellij.lexer.LexerPosition

class OverLexer: Lexer() {

    private var buffer: CharSequence = ""
    private var bufferEnd = 0
    private var tokenStart = 0
    private var tokenEnd = 0
    private var tokenType: IElementType? = null
    private val operators = listOf(
        "==", "!=", "<=", ">=", "&&", "||", "..",
        "+", "-", "*", "/", "%", "=", "<", ">", "!"
    )
    private var lexerState = 0
    override fun start(
        buffer: CharSequence,
        startOffset: Int,
        endOffset: Int,
        initialState: Int
    ) {
        this.buffer = buffer
        this.bufferEnd = endOffset
        this.tokenStart = startOffset
        this.tokenEnd = startOffset
        this.lexerState = initialState
        advance()
    }

    override fun getState() = lexerState

    override fun getTokenType() = tokenType

    override fun getTokenStart() = tokenStart

    override fun getTokenEnd() = tokenEnd

    override fun getCurrentPosition(): LexerPosition {
        return object : LexerPosition {
            override fun getOffset() = tokenStart
            override fun getState() = lexerState
        }
    }

    override fun restore(position: LexerPosition) {
        tokenStart = position.offset
        tokenEnd = position.offset
        lexerState = position.state
        advance()
    }

    override fun advance() {
        if (tokenEnd >= bufferEnd) {
            tokenType = null
            return
        }
        tokenStart = tokenEnd
        when {
            buffer[tokenEnd].isDigit() -> {
                while (tokenEnd < bufferEnd && buffer[tokenEnd].isDigit()) {
                    tokenEnd++
                }

                if (
                    tokenEnd + 1 < bufferEnd &&
                    buffer[tokenEnd] == '.' &&
                    buffer[tokenEnd + 1] != '.' &&
                    buffer[tokenEnd + 1].isDigit()
                ) {
                    tokenEnd++

                    while (tokenEnd < bufferEnd && buffer[tokenEnd].isDigit()) {
                        tokenEnd++
                    }
                }
                tokenType = OverTokenTypes.NUMBER
            }

            buffer[tokenEnd].isWhitespace() -> {
                while (tokenEnd < bufferEnd && buffer[tokenEnd].isWhitespace()) {
                    tokenEnd++
                }
                tokenType = OverTokenTypes.WHITE_SPACE
            }

            buffer[tokenEnd].isLetter() || buffer[tokenEnd] == '_' -> {
                while (
                    tokenEnd < bufferEnd &&
                    (buffer[tokenEnd].isLetterOrDigit() || buffer[tokenEnd] == '_')
                ) {
                    tokenEnd++
                }

                val word = buffer.subSequence(tokenStart, tokenEnd).toString()

                tokenType = if (word in OverTokenTypes.KEYWORDS) {
                    OverTokenTypes.KEYWORD
                } else {
                    OverTokenTypes.IDENTIFIER
                }
            }

            buffer[tokenEnd] == '"' -> {
                tokenEnd++

                while (tokenEnd < bufferEnd && buffer[tokenEnd] != '"') {
                    if (buffer[tokenEnd] == '\\' && tokenEnd + 1 < bufferEnd) {
                        tokenEnd++
                    }

                    tokenEnd++
                }

                if (tokenEnd < bufferEnd) {
                    tokenEnd++
                }

                tokenType = OverTokenTypes.STRING
            }
            buffer.startsWith("//", tokenEnd) -> {
                tokenEnd += 2

                while (
                    tokenEnd + 1 < bufferEnd &&
                    !buffer.startsWith("//", tokenEnd)
                ) {
                    tokenEnd++
                }

                if (tokenEnd + 1 < bufferEnd) {
                    tokenEnd += 2
                }

                tokenType = OverTokenTypes.COMMENT
            }
            operators.firstOrNull {
                buffer.startsWith(it, tokenEnd)
            } != null -> {
                val operator = operators.first {
                    buffer.startsWith(it, tokenEnd)
                }

                tokenEnd += operator.length
                tokenType = OverTokenTypes.OPERATOR
            }
            buffer[tokenEnd] in "()" -> {
                tokenEnd++
                tokenType = OverTokenTypes.PARENTHESES
            }

            buffer[tokenEnd] in "{}" -> {
                tokenEnd++
                tokenType = OverTokenTypes.BRACES
            }

            buffer[tokenEnd] in "[]" -> {
                tokenEnd++
                tokenType = OverTokenTypes.BRACKETS
            }

            buffer[tokenEnd] == ',' -> {
                tokenEnd++
                tokenType = OverTokenTypes.COMMA
            }

            buffer[tokenEnd] == '.' -> {
                tokenEnd++
                tokenType = OverTokenTypes.DOT
            }
            else -> {
                tokenEnd++
                tokenType = OverTokenTypes.BAD_CHARACTER
            }
        }
    }

    override fun getBufferSequence() = buffer

    override fun getBufferEnd() = bufferEnd
}