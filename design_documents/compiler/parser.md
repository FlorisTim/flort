# Parser

The parser will obtain a vector of tokens from the lexer, and it has a few methods to read those tokens.

some of these methods do the parsing and some are used by the parsing, so for example when it asks "next token" and the next actual token is "5", then it will call the parse_number function, which returns a token that is either of range variant or a number variant a number or none.

 

## Numbers
when it encounters `5` `.` `4`, it parses the first number, then looks if it sees anything unrelated to a number (like `)` or `;`) if it does it returns the number, if it sees `..` 

the number after the decimal is tested to see if it ends in P or E, which means the next token is a `+` or a `-`, afterwards there would be a digit for the power, which also ends with the type like D or F, in the second while parsing the number after the decimal point it will also check if it comes across a P or E which will split the number and automatically act like it had a `+` after the P or E

the first number will also be cycled through to get the base of the number (0 for octal, 0x for hex etc..).

it has 5 values:

- the base (default: 10)
- first value (default skips the parsing and makes it 0)
- second value (same as first value)
- third value (an i8 that defaults to 1)
- the type as a string literal (defaults to nothing)

which turns into another 4 values

- the length of the second number
- first number turned into a u64 based on the base and the first string
- second number same treatment as first

based on the type as a string literal it should return an enum.

when theres a decimal point both numbers get turned into f64's

the total value becomes `(first + second / base.pow(second_str_length)).pow(power)`



then gets put in an enum based on the type

`d` --> `Double(n)`
`_` --> `Integer(n)`

when n is a float while the type isnt it throws an error.
