//! The token loop of `antlr_lex`.

use std::ops::DerefMut;
use std::ptr;

use crate::errors::ANTLRError;
use crate::lexer::{BaseLexer, Lexer as _, LexerRecog};
use crate::token::{CommonToken, Token, TOKEN_EOF};
use crate::token_factory::CommonTokenFactory;
use crate::token_source::TokenSource as _;
use crate::InputStream;

use super::grammar::LexOutput;
use super::overlay::AntlrToken;
use super::session::ErrorCollector;

/// The lexer type of [`lex_all`]: a generated lexer dereferences to it.
type FfiLexer<'a, Ext> = BaseLexer<'a, 'a, Ext, InputStream<'a>, CommonTokenFactory<'a, 'a>>;

/// Lexes the input of `lexer` from the lexer mode with index `mode`, for a
/// generated [`LexFn`](super::LexFn).
///
/// `mode_count` is the number of modes of the lexer. The function attaches
/// `errors` to the lexer in place of the default console listener. It
/// collects the tokens of all channels up to the first token with the type
/// EOF. The skipped tokens are not in the output, and the token index of
/// each token is its position in the output.
///
/// Returns `Ok(None)` when `mode` is not less than `mode_count`.
///
/// # Errors
///
/// Returns an error when the input has more than `i32::MAX` tokens.
pub fn lex_all<'a, L, Ext>(
    mut lexer: L,
    mode: u32,
    mode_count: usize,
    errors: &ErrorCollector,
) -> Result<Option<LexOutput>, ANTLRError>
where
    L: DerefMut<Target = FfiLexer<'a, Ext>>,
    Ext: LexerRecog<'a, 'a, CommonTokenFactory<'a, 'a>, FfiLexer<'a, Ext>> + 'static,
{
    // An invalid mode does not stop `next_token`: it gives one recognition
    // error for each character. Thus reject the mode before the first token.
    let Some(mode) = usize::try_from(mode).ok().filter(|&mode| mode < mode_count) else {
        return Ok(None);
    };
    lexer.remove_error_listeners();
    lexer.add_error_listener(errors.lexer_listener());
    lexer.set_mode(mode);
    let mut tokens = Vec::with_capacity(16);
    loop {
        let token: &'a mut CommonToken<'a> = lexer.next_token();
        let index = tokens.len();
        if i32::try_from(index).is_err() {
            return Err(ANTLRError::illegal_state(
                "the input has too many tokens: token indexes are 32-bit".to_owned(),
            ));
        }
        token.set_token_index(index as isize);
        let is_eof = token.get_token_type() == TOKEN_EOF;
        tokens.push(ptr::from_ref(token).cast::<AntlrToken>());
        if is_eof {
            break;
        }
    }
    // `into_boxed_slice` can reallocate the buffer to remove the spare
    // capacity. Thus the session keeps the `Vec`.
    Ok(Some(LexOutput { tokens }))
}
