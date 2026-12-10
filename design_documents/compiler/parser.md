# Parser

The parser should turn the lexed text into a tree like structure.

some of these methods do the parsing and some are used by the parsing, so for example when it asks "next token" and the next actual token is "5", then it will call the parse_number function, which returns a token that is either of range variant or a number variant a number or none.


## Numbers
the function references a string slice from the original source code based on the next few tokens, if token A is a number and token B is a decimal then it parses

AB

if token C is a +, check if token B ends with 'E', that means that its to the power of something (and a 64 bit float), if it does add it to the string and also add token D

## Classes
Every function or variable outside a defined class gets put inside a main class, this is configurable per language.

python and js should allow it while java should require a specific class,.

when the parser consumes tokens  and comes across a class keyword, depending on the lanugage on how, it should create a new instance of a ClassDescription struct.

once inside the class a flag should be switched that says its looking for methods and global variables, only when inside a method or a variable should parsing into a tree actually happen

````rust
struct ClassDescription{
    name: &str,
    fields: Vec<FieldDescription>,
    methods: Vec<MethodDescription>,
    /* field for holding required generic arguments and their restrictions */
}
````

## Methods

When encountering a method (and inside a class), the parser creates a new instance of the MethodDescription and start editing it using the same method as classes

```rust
struct MethodDescription{
    return_type:  Type, //where Type is an Enum
    name: &str,
    /* field for holding required generic arguments and their restrictions */
    /* field for holding tree of instructions inside method */
}
```
Example of the Type enum
```rust
enum Type {
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
    F32,
    F64,
    Bool,
    Str,
    Custom(&str)
}
```

## Fields

when a field is encountered, it will create a new instance of the FieldDescription
```rust
struct FieldDescription{
    value_type: Type,
    name: &str,
    /* field for holding required generic arguments and their restrictions */
    /* field for holding tree of instructions inside method */
}
```
The  expression after the equals sign will be parsed as code, thats why its a tree.

## Code parsing
so this should theoretically only happen inside of a function or at the setter of a default value of a field.

there are a couple of built in functions, the standard library will be written in rust and will not be compiled and ran by the vm, for example when you would call `string.index_of("hi")` it will compile to a few bytes calling a built in method, not to a method call in the output binary.

apart from that any method called on an object or a returned value of a previous method will be nested, so `string.index_of("hi")` should always become `Str::index_of(string,"hi")` Str:: for making clear to the semantic analyser that it is supposed to be applied to objects of that type.

something like `object.value` should also be turned into a `Object::get_value(object)` for every field a getter is created, and a setter.
 
### Variables

Variables should become methods too, simply turning `int a = 5;` into `init<I32>(Identifier(a),5)` is whats supposed to make it work, the Identifier(a) part is later handled by the semantic analyser

### Expressions

Expressions are handled with pratt parsing.

by giving every operator a weight you can easily turn flat expressions into trees

for example if you have `1 + 2 * 3`


because * has a heavier weight it should attract the 2 and 3, so it becomes `1 + (2*3)`,
which now leaves 2 expressions and an operator, which can cleanly be turned into`(1 + (2*3))`.

this can be done by having an enum

```rust
enum ExpressionNode{
    Operator(&str,[ExpressionNode; 2]),
    SingleOperator(&str,Box<ExpressionNode>),
    Code(Tree)
}
```

### Turning all this into a tree

blehh figure it the fuck out