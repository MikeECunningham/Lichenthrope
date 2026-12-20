// Lichenthrope, altered bindings for AngelScript 2.32 as_parser. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2017 Andreas Jonsson

   This software is provided 'as-is', without any express or implied
   warranty. In no event will the authors be held liable for any
   damages arising from the use of this software.

   Permission is granted to anyone to use this software for any
   purpose, including commercial applications, and to alter it and
   redistribute it freely, subject to the following restrictions:

   1. The origin of this software must not be misrepresented; you
      must not claim that you wrote the original software. If you use
      this software in a product, an acknowledgment in the product
      documentation would be appreciated but is not required.

   2. Altered source versions must be plainly marked as such, and
      must not be misrepresented as being the original software.

   3. This notice may not be removed or altered from any source
      distribution.

   The original version of this library can be located at:
   http://www.angelcode.com/angelscript/

   Andreas Jonsson
   andreas@angelcode.com
*/

//
// as_parser.cpp
//
// This class parses the script code and builds a tree for compilation
//
//
// I've documented the syntax in Extended BNF. You'll find it by doing a search in
// this file by "BNF:". The starting point for the script language is SCRIPT ::=.
//
// Ref: http://matt.might.net/articles/grammars-bnf-ebnf/
//
// ( )  - used for grouping
// { }  - 0 or more repetitions
// [ ]  - optional
//  |   - or
// ' '  - token
//

#include "as_config.h"
#include "as_parser.h"
#include "as_tokendef.h"
#include "as_texts.h"
#include "as_debug.h"

BEGIN_AS_NAMESPACE



// Parse a template declaration: IDENTIFIER '<' 'class'? IDENTIFIER '>'

// BNF: SCOPE ::= ['::'] {IDENTIFIER '::'} [IDENTIFIER ['<' TYPE {',' TYPE} '>'] '::']

// BNF: TYPEMOD ::= ['&' ['in' | 'out' | 'inout']]

// BNF: TYPE ::= ['const'] SCOPE DATATYPE ['<' TYPE {',' TYPE} '>'] { ('[' ']') | '@' }

// This parses a template type list, e.g. <type, type, type>
// If 'required' is false, and the template type list is not valid,
// then no change will be done and the function returns false. This
// can be used as do an optional parsing

// BNF: DATATYPE ::= (IDENTIFIER | PRIMTYPE | '?' | 'auto')

// BNF: PRIMTYPE ::= 'void' | 'int' | 'int8' | 'int16' | 'int32' | 'int64' | 'uint' | 'uint8' | 'uint16' | 'uint32' | 'uint64' | 'float' | 'double' | 'bool'

// BNF: IDENTIFIER ::= single token:  starts with letter or _, can include any letter and digit, same as in C++

// BNF: PARAMLIST ::= '(' ['void' | (TYPE TYPEMOD [IDENTIFIER] ['=' EXPR] {',' TYPE TYPEMOD [IDENTIFIER] ['=' EXPR]})] ')'

// This function will return true if the current token is not a template, or if it is and
// the following has a valid syntax for a template type. The source position will be left
// at the first token after the type in case of success

// BNF: CAST ::= 'cast' '<' TYPE '>' '(' ASSIGN ')'

// BNF: EXPRVALUE ::= 'void' | CONSTRUCTCALL | FUNCCALL | VARACCESS | CAST | LITERAL | '(' ASSIGN ')' | LAMBDA

// BNF: LITERAL ::= NUMBER | STRING | BITS | 'true' | 'false' | 'null'
// BNF: NUMBER ::= single token:  includes integers and real numbers, same as C++
// BNF: STRING ::= single token:  single quoted ', double quoted ", or heredoc multi-line string """
// BNF: BITS ::= single token:  binary 0b or 0B, octal 0o or 0O, decimal 0d or 0D, hexadecimal 0x or 0X

// BNF: LAMBDA ::= 'function' '(' [IDENTIFIER {',' IDENTIFIER}] ')' STATBLOCK

// BNF: FUNCCALL ::= SCOPE IDENTIFIER ARGLIST

// BNF: VARACCESS ::= SCOPE IDENTIFIER

// BNF: CONSTRUCTCALL ::= TYPE ARGLIST

// BNF: ARGLIST ::= '(' [IDENTIFIER ':'] ASSIGN {',' [IDENTIFIER ':'] ASSIGN} ')'

// BNF: ASSIGN ::= CONDITION [ ASSIGNOP ASSIGN ]

// BNF: CONDITION ::= EXPR ['?' ASSIGN ':' ASSIGN]

// BNF: EXPR ::= EXPRTERM {EXPROP EXPRTERM}

// BNF: EXPRTERM ::= ([TYPE '='] INITLIST) | ({EXPRPREOP} EXPRVALUE {EXPRPOSTOP})

// BNF: EXPRPREOP ::= '-' | '+' | '!' | '++' | '--' | '~' | '@'

// BNF: EXPRPOSTOP ::= ('.' (FUNCCALL | IDENTIFIER)) | ('[' [IDENTIFIER ':'] ASSIGN {',' [IDENTIFIER ':' ASSIGN} ']') | ARGLIST | '++' | '--'

// BNF: EXPROP ::= MATHOP | COMPOP | LOGICOP | BITOP
// BNF: MATHOP ::= '+' | '-' | '*' | '/' | '%' | '**'
// BNF: COMPOP ::= '==' | '!=' | '<' | '<=' | '>' | '>=' | 'is' | '!is'
// BNF: LOGICOP ::= '&&' | '||' | '^^' | 'and' | 'or' | 'xor'
// BNF: BITOP ::= '&' | '|' | '^' | '<<' | '>>' | '>>>'

// BNF: ASSIGNOP ::= '=' | '+=' | '-=' | '*=' | '/=' | '|=' | '&=' | '^=' | '%=' | '**=' | '<<=' | '>>=' | '>>>='

// BNF: IMPORT ::= 'import' TYPE ['&'] IDENTIFIER PARAMLIST 'from' STRING ';'

// BNF: SCRIPT ::= {IMPORT | ENUM | TYPEDEF | CLASS | MIXIN | INTERFACE | FUNCDEF | VIRTPROP | VAR | FUNC | NAMESPACE | ';'}

// BNF: NAMESPACE ::= 'namespace' IDENTIFIER '{' SCRIPT '}'

// BNF: ENUM ::= {'shared' | 'external'} 'enum' IDENTIFIER (';' | ('{' IDENTIFIER ['=' EXPR] {',' IDENTIFIER ['=' EXPR]} '}'))

// BNF: FUNCDEF ::= {'external' | 'shared'} 'funcdef' TYPE ['&'] IDENTIFIER PARAMLIST ';'

// BNF: FUNC ::= {'shared' | 'external'} ['private' | 'protected'] [((TYPE ['&']) | '~')] IDENTIFIER PARAMLIST ['const'] {'override' | 'final'} (';' | STATBLOCK)

// BNF: INTFMTHD ::= TYPE ['&'] IDENTIFIER PARAMLIST ['const'] ';'

// BNF: VIRTPROP ::= ['private' | 'protected'] TYPE ['&'] IDENTIFIER '{' {('get' | 'set') ['const'] [('override' | 'final')] (STATBLOCK | ';')} '}'

// BNF: INTERFACE ::= {'external' | 'shared'} 'interface' IDENTIFIER (';' | ([':' IDENTIFIER {',' IDENTIFIER}] '{' {VIRTPROP | INTFMTHD} '}'))

// BNF: MIXIN ::= 'mixin' CLASS

// BNF: CLASS ::= {'shared' | 'abstract' | 'final' | 'external'} 'class' IDENTIFIER (';' | ([':' IDENTIFIER {',' IDENTIFIER}] '{' {VIRTPROP | FUNC | VAR | FUNCDEF} '}'))

// BNF: STATBLOCK ::= '{' {VAR | STATEMENT} '}'

// BNF: INITLIST ::= '{' [ASSIGN | INITLIST] {',' [ASSIGN | INITLIST]} '}'

// BNF: VAR ::= ['private'|'protected'] TYPE IDENTIFIER [( '=' (INITLIST | EXPR)) | ARGLIST] {',' IDENTIFIER [( '=' (INITLIST | EXPR)) | ARGLIST]} ';'

// BNF: STATEMENT ::= (IF | FOR | WHILE | RETURN | STATBLOCK | BREAK | CONTINUE | DOWHILE | SWITCH | EXPRSTAT)

// BNF: EXPRSTAT ::= [ASSIGN] ';'

// BNF: SWITCH ::= 'switch' '(' ASSIGN ')' '{' {CASE} '}'

// BNF: CASE ::= (('case' EXPR) | 'default') ':' {STATEMENT}

// BNF: IF ::= 'if' '(' ASSIGN ')' STATEMENT ['else' STATEMENT]

// BNF: FOR ::= 'for' '(' (VAR | EXPRSTAT) EXPRSTAT [ASSIGN {',' ASSIGN}] ')' STATEMENT

// BNF: WHILE ::= 'while' '(' ASSIGN ')' STATEMENT

// BNF: DOWHILE ::= 'do' STATEMENT 'while' '(' ASSIGN ')' ';'

// BNF: RETURN ::= 'return' [ASSIGN] ';'

// BNF: BREAK ::= 'break' ';'

// BNF: CONTINUE ::= 'continue' ';'

// TODO: typedef: Typedefs should accept complex types as well
// BNF: TYPEDEF ::= 'typedef' PRIMTYPE IDENTIFIER ';'

END_AS_NAMESPACE

namespace { namespace check_AS_C_PARSER_BUILDER { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, builder)==16, "Check AS_C_PARSER_BUILDER offset"); } }
namespace { namespace check_AS_C_BUILDER_ENGINE { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, engine)==16, "Check AS_C_BUILDER_ENGINE offset"); } }
namespace { namespace check_AS_C_PARSER_ENGINE { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, engine)==8, "Check AS_C_PARSER_ENGINE offset"); } }
namespace { namespace check_AS_C_PARSER_SCRIPT { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, script)==24, "Check AS_C_PARSER_SCRIPT offset"); } }
namespace { namespace check_AS_C_PARSER_SCRIPT_NODE { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, scriptNode)==32, "Check AS_C_PARSER_SCRIPT_NODE offset"); } }
namespace { namespace check_AS_C_PARSER_CHECK_VALID_TYPES { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, checkValidTypes)==2, "Check AS_C_PARSER_CHECK_VALID_TYPES offset"); } }
namespace { namespace check_AS_C_PARSER_IS_PARSING_APP_INTERFACE { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, isParsingAppInterface)==3, "Check AS_C_PARSER_IS_PARSING_APP_INTERFACE offset"); } }
namespace { namespace check_AS_C_PARSER_ERROR_WHILE_PARSING { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, errorWhileParsing)==0, "Check AS_C_PARSER_ERROR_WHILE_PARSING offset"); } }
namespace { namespace check_AS_C_PARSER_IS_SYNTAX_ERROR { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, isSyntaxError)==1, "Check AS_C_PARSER_IS_SYNTAX_ERROR offset"); } }
namespace { namespace check_AS_C_PARSER_SOURCE_POS { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, sourcePos)==88, "Check AS_C_PARSER_SOURCE_POS offset"); } }
namespace { namespace check_AS_C_PARSER_LAST_TOKEN { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, lastToken)==64, "Check AS_C_PARSER_LAST_TOKEN offset"); } }
namespace { namespace check_S_TOKEN_POS { using lc_type=sToken; static_assert(__builtin_offsetof(lc_type, pos)==8, "Check S_TOKEN_POS offset"); } }
namespace { namespace check_S_TOKEN_TYPE { using lc_type=sToken; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_TOKEN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MEMORY_MGR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, memoryMgr)==16, "Check AS_C_SCRIPT_ENGINE_MEMORY_MGR offset"); } }
namespace { namespace check_AS_C_PARSER_TEMP_STRING { using lc_type=asCParser; static_assert(__builtin_offsetof(lc_type, tempString)==40, "Check AS_C_PARSER_TEMP_STRING offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, code)==24, "Check AS_C_SCRIPT_CODE_CODE offset"); } }
namespace { namespace check_S_TOKEN_LENGTH { using lc_type=sToken; static_assert(__builtin_offsetof(lc_type, length)==16, "Check S_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_LAST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, lastChild)==56, "Check AS_C_SCRIPT_NODE_LAST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_POS { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenPos)==8, "Check AS_C_SCRIPT_NODE_TOKEN_POS offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_LENGTH { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenLength)==16, "Check AS_C_SCRIPT_NODE_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE_LENGTH { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, codeLength)==32, "Check AS_C_SCRIPT_CODE_CODE_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TOK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, tok)==2184, "Check AS_C_SCRIPT_ENGINE_TOK offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_NAME { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_SCRIPT_CODE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
static_assert(sizeof(sToken) == 24, "Compiler record layout");
