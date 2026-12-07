# Lexer

The lexer will be based on a few simple rules, it has 3 reading modes,

- Normal
- Syntax
- String

Theres also a mutable vector of structs that hold the string slice to the token and the metadata like its character index and the line of code and possibly its reading mode.

the lexer will have 3 arrays, one with chars like "abcde_123" and one with chars like "!@#$%" and another one with tuples that have strings like ("\\"","\\""), this is for recognizing strings.

the lexer will start on Normal mode and increases the view of the string slice until it reaches a character from the Syntax array, after which it will push the token with the string slice and its metadata, and it will switch the reading mode to Syntax. (whenever it reaches the given split char like space it will also split off the token but not change the reading mode, and when the amount of bytes in the slice is zero it does not emit any token, the space splitter rule does not apply when in string mode)

When the current string slice equals one of the starting strings so for every tuple.0 it will set the string type value to its index and change reading mode to string, also if it first reads " and then "" and "" is a different type of string it gets changed to that type, then every next character it consumes will test if it ends with the corresponding ending (after the beginning becomes invalid, to avoid the beginning being seen as the end)

the parser will parse the strings, the lexers metadata will also have a guess as to what the token is, like a keyword (like class and for and if) or if its a valid number, these are done by making calls to the parsers implementation, same with injecting code into a string when parsing, the parser will call the lexer to parse the code inside any brackets.

example:

``let a = 5.4;`` should become `let` `a` `=` `5` `.` `4`

``let range = 0..1;`` should become `let` `range` `=` `0` `..` `1`

``let string = "hello"`` should become `let` `string` `=` `"hello"`

the parser handles the parsing that turns 5 . 4 into (5 * 1) + (4 * 0.1)

There will also be a list of valid syntax char which once it reaches an unkown string slice will emit the last valid token, this only gets applied in Syntax mode and reads from a list of valid symbols, which it possibly generates from less symbols (like having '+' as addition, it will recognize '+=' as valid too).

this is to make scenarios like `a +=.5` not become `a` `+=.` `5`