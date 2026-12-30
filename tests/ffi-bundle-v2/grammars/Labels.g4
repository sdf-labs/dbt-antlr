grammar Labels;

s : root_expr=e
  | '{' blk '}'
  ;

e : lhs=e '+' rhs=e      # sum
  | lhs=e op='*' rhs=e   # prod
  | val=atom             # leaf
  ;

atom
  : INT                  # num
  | ID                   # ident
  | '(' inner=e ')'      # group
  | operand=atom '++'       # bump
  | operand=atom '--'       # drop
  ;

blk : s ;

BANG : '!' ;
TILDE : '~' ;
INT : '0'..'9'+ ;
ID : 'a'..'z'+ ;
WS : (' '|'\n') -> skip ;
