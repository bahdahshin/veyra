" Source this file in a .vy buffer.
syntax clear
syntax keyword veyraDecl fn proof let
syntax keyword veyraControl if else
syntax keyword veyraType bool u8 u32 unit
syntax keyword veyraBuiltin get print
syntax keyword veyraBool true false
syntax match veyraNumber /\<\d\+\(u8\|u32\)\?\>/
syntax region veyraString start=/"/ skip=/\\\\\|\\"/ end=/"/ oneline
syntax match veyraComment +//.*$+
highlight default link veyraDecl Keyword
highlight default link veyraControl Conditional
highlight default link veyraType Type
highlight default link veyraBuiltin Function
highlight default link veyraBool Boolean
highlight default link veyraNumber Number
highlight default link veyraString String
highlight default link veyraComment Comment
let b:current_syntax = "veyra"
