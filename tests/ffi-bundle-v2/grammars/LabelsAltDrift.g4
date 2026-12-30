grammar LabelsAltDrift;

s : q=e
  | '{' blk '}'
  ;

e : a=e op='*' b=e   # multiply
  | a=e '+' b=e      # add
  | INT              # anInt
  | '(' x=e ')'      # parens
  | x=e '++'         # inc
  | x=e '--'         # dec
  | ID               # anID
  ;

blk : s ;

ID : 'a'..'z'+ ;
INT : '0'..'9'+ ;
WS : (' '|'\n') -> skip ;
