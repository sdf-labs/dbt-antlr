/* SPDX-License-Identifier: BSD-3-Clause */

/*
 * A smoke test of `include/antlr.h` against the static library of the test
 * bundle. `c_smoke_test.sh` compiles this file as C and as C++.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "antlr.h"

#define CHECK(condition)                                                            \
  do {                                                                              \
    if (!(condition)) {                                                             \
      fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #condition); \
      exit(1);                                                                      \
    }                                                                               \
  } while (0)

static bool text_eq(const char *text, size_t len, const char *expected) {
  if (text != NULL && len == strlen(expected) && memcmp(text, expected, len) == 0) {
    return true;
  }
  fprintf(stderr, "expected \"%s\", got \"%.*s\"\n", expected, (int)len, text != NULL ? text : "");
  return false;
}

static bool str_eq(AntlrStr str, const char *expected) {
  return text_eq(str.ptr, str.len, expected);
}

static int32_t lookup(const char *name) {
  return antlr_grammar_lookup(name, strlen(name));
}

static AntlrSession *parse(const char *grammar, uint32_t rule_index, const char *input,
                           size_t input_len) {
  AntlrSession *session = antlr_parse(lookup(grammar), rule_index, input, input_len);
  CHECK(session != NULL);
  return session;
}

static AntlrSession *lex(const char *grammar, uint32_t mode, const char *input, size_t input_len) {
  AntlrSession *session = antlr_lex(lookup(grammar), mode, input, input_len);
  CHECK(session != NULL);
  return session;
}

static const AntlrSessionInfo *parsed(const AntlrSession *session) {
  const AntlrSessionInfo *info = antlr_session_info(session);
  CHECK(info != NULL);
  CHECK(info->status == ANTLR_STATUS_OK);
  CHECK(info->root != NULL);
  CHECK(info->tokens == NULL && info->token_count == 0);
  return info;
}

static const AntlrSessionInfo *lexed(const AntlrSession *session) {
  const AntlrSessionInfo *info = antlr_session_info(session);
  CHECK(info != NULL);
  CHECK(info->status == ANTLR_STATUS_OK);
  CHECK(info->root == NULL);
  CHECK(info->tokens != NULL && info->token_count > 0);
  for (size_t index = 0; index < info->token_count; index++) {
    CHECK(info->tokens[index]->token_index == (int32_t)index);
  }
  CHECK(antlr_token_type(info->tokens[info->token_count - 1]) == ANTLR_TOKEN_EOF);
  return info;
}

static void check_status(AntlrSession *session, int32_t status) {
  const AntlrSessionInfo *info = antlr_session_info(session);
  size_t len = 0;
  CHECK(info != NULL);
  CHECK(info->status == status);
  CHECK(info->root == NULL);
  CHECK(info->tokens == NULL && info->token_count == 0);
  CHECK(info->message.ptr != NULL && info->message.len > 0);
  CHECK(antlr_node_to_string_tree(session, NULL, &len) == NULL);
  antlr_session_free(session);
}

static void check_string_tree(const AntlrSession *session, const AntlrTreeNode *node,
                              const char *expected) {
  size_t len = 0;
  char *tree = antlr_node_to_string_tree(session, node, &len);
  CHECK(text_eq(tree, len, expected));
  antlr_string_free(tree, len);
}

static AntlrStr token_text(const AntlrSessionInfo *info, const char *input,
                           const AntlrToken *token) {
  AntlrStr text;
  if (token->source == info->primary_source && antlr_token_type(token) != ANTLR_TOKEN_EOF) {
    text.ptr = input + token->start;
    text.len = (size_t)(token->stop - token->start + 1);
  } else {
    text.ptr = antlr_token_text_fallback(token, &text.len);
  }
  return text;
}

typedef struct {
  const AntlrSessionInfo *info;
  const char *input;
  char text[128];
  size_t len;
  uint32_t terminal_count;
  uint32_t error_count;
} Leaves;

static void collect_leaves(Leaves *leaves, const AntlrTreeNode *node) {
  if (antlr_node_is_rule(node)) {
    uint32_t count = antlr_rule_child_count(node);
    const AntlrTreeNode *const *children = antlr_rule_children(node);
    for (uint32_t index = 0; index < count; index++) {
      const AntlrTreeNode *child = antlr_rule_child(node, index);
      CHECK(child == children[index]);
      if (antlr_node_is_rule(child)) {
        CHECK(antlr_rule_parent(child) == node);
      }
      collect_leaves(leaves, child);
    }
    return;
  }
  if (node->node_tag == ANTLR_NODE_TAG_ERROR) {
    leaves->error_count++;
  } else {
    CHECK(node->node_tag == ANTLR_NODE_TAG_TERMINAL);
    leaves->terminal_count++;
  }
  const AntlrToken *token = antlr_leaf_symbol(node);
  CHECK(token != NULL);
  CHECK(antlr_token_channel(token) == 0);
  AntlrStr text = token_text(leaves->info, leaves->input, token);
  CHECK(text.ptr != NULL);
  CHECK(leaves->len + text.len < sizeof leaves->text);
  memcpy(leaves->text + leaves->len, text.ptr, text.len);
  leaves->len += text.len;
}

static void test_registry(void) {
  CHECK(antlr_abi_version() == ANTLR_ABI_VERSION);
  CHECK(!antlr_set_nesting_limits(16 * 1024 * 1024, 1000));
  CHECK(lookup("csv") >= 0);
  CHECK(lookup("labels") >= 0);
  CHECK(lookup("keywords") >= 0);
  CHECK(lookup("labelkinds") >= 0);
  CHECK(lookup("missing") == -1);
  CHECK(antlr_grammar_info(-1) == NULL);

  const AntlrGrammarInfo *csv = antlr_grammar_info(lookup("csv"));
  CHECK(csv != NULL);
  CHECK(str_eq(csv->name, "CSV"));
  CHECK(csv->rule_count == 4);
  CHECK(str_eq(csv->rules[0].name, "csvFile"));
  CHECK(csv->rules[0].is_entry);
  CHECK(csv->rules[0].alt_label_count == 0);

  const AntlrGrammarInfo *keywords = antlr_grammar_info(lookup("keywords"));
  CHECK(keywords != NULL);
  CHECK(str_eq(keywords->rules[4].name, "nested"));
  CHECK(!keywords->rules[4].is_entry);
}

static void test_token_decode(void) {
  AntlrToken eof = {NULL, (INT32_C(1) << ANTLR_TOKEN_TYPE_BITS) - 1, 0, 0, 0};
  CHECK(antlr_token_type(&eof) == ANTLR_TOKEN_EOF);
  CHECK(antlr_token_channel(&eof) == 0);

  AntlrToken hidden = {NULL, (INT32_C(1) << ANTLR_TOKEN_TYPE_BITS) + 5, 0, 0, 0};
  CHECK(antlr_token_type(&hidden) == 5);
  CHECK(antlr_token_channel(&hidden) == 1);

  AntlrToken negative = {NULL, -(INT32_C(1) << ANTLR_TOKEN_TYPE_BITS) + 5, 0, 0, 0};
  CHECK(antlr_token_type(&negative) == 5);
  CHECK(antlr_token_channel(&negative) == -1);
}

static void test_csv_tree(void) {
  const char *input = "a,b,c,d\nx\n";
  AntlrSession *session = parse("csv", 0, input, strlen(input));
  const AntlrSessionInfo *info = parsed(session);
  CHECK(info->syntax_error_count == 0);

  const AntlrTreeNode *root = info->root;
  CHECK(antlr_node_is_rule(root));
  CHECK(root->node_tag == ANTLR_NODE_TAG_FIRST_RULE);
  CHECK(antlr_rule_parent(root) == NULL);
  CHECK(antlr_rule_child_count(root) == 2);
  CHECK(antlr_rule_start(root)->start == 0);
  CHECK(antlr_rule_stop(root)->stop == (int32_t)strlen(input) - 1);

  const AntlrTreeNode *header_row = antlr_rule_child(antlr_rule_child(root, 0), 0);
  CHECK(antlr_rule_child_count(header_row) == 8);
  CHECK(header_row->body.rule.children.cap != 0);
  const AntlrTreeNode *row = antlr_rule_child(root, 1);
  CHECK(antlr_rule_child_count(row) == 2);
  CHECK(row->body.rule.children.cap == 0);

  Leaves leaves = {info, input, {0}, 0, 0, 0};
  collect_leaves(&leaves, root);
  CHECK(leaves.terminal_count == 10);
  CHECK(leaves.error_count == 0);
  CHECK(text_eq(leaves.text, leaves.len, input));

  const AntlrToken *x = antlr_leaf_symbol(antlr_rule_child(antlr_rule_child(row, 0), 0));
  uint32_t line = 0;
  int32_t column = -1;
  CHECK(antlr_token_location(x, &line, &column));
  CHECK(line == 2 && column == 0);

  check_string_tree(
      session, root,
      "(csvFile (hdr (row (field a) , (field b) , (field c) , (field d) \\n)) (row (field x) \\n))");
  check_string_tree(session, row, "(row (field x) \\n)");
  antlr_session_free(session);
}

static void test_error_recovery(void) {
  const char *input = "{ (a + 1 }";
  AntlrSession *session = parse("labels", 0, input, strlen(input));
  const AntlrSessionInfo *info = parsed(session);

  CHECK(info->syntax_error_count == 1);
  const AntlrSyntaxError *error = &info->syntax_errors[0];
  CHECK(error->origin == ANTLR_ERROR_ORIGIN_PARSER);
  CHECK(error->line == 1 && error->column == 9);
  CHECK(str_eq(error->message, "missing ')' at '}'"));

  Leaves leaves = {info, input, {0}, 0, 0, 0};
  collect_leaves(&leaves, info->root);
  CHECK(leaves.error_count == 1);
  CHECK(text_eq(leaves.text, leaves.len, "{(a+1<missing ')'>}"));
  check_string_tree(session, info->root, "(s { (blk (s (e ( (e (e a) + (e 1)) <missing ')'>))) })");
  antlr_session_free(session);
}

static void test_alt_labels(void) {
  const char *input = "1 + a * 2";
  AntlrSession *session = parse("labels", 1, input, strlen(input));
  const AntlrTreeNode *root = parsed(session)->root;
  const AntlrGrammarInfo *labels = antlr_grammar_info(lookup("labels"));
  const AntlrRuleInfo *rule = &labels->rules[root->node_tag - ANTLR_NODE_TAG_FIRST_RULE];
  CHECK(str_eq(rule->name, "e"));
  CHECK(root->label_tag < rule->alt_label_count);
  CHECK(str_eq(rule->alt_labels[root->label_tag], "add"));
  antlr_session_free(session);
}

static void test_element_labels(void) {
  const AntlrGrammarInfo *labels = antlr_grammar_info(lookup("labels"));
  const char *input = "1 + a * (2)";
  AntlrSession *session = parse("labels", 1, input, strlen(input));
  const AntlrSessionInfo *info = parsed(session);
  const AntlrTreeNode *add = info->root;
  const AntlrLabelTable *table = antlr_node_label_table(labels, add);
  CHECK(table->label_count == 2);
  const AntlrLabelInfo *a = &table->labels[0];
  CHECK(str_eq(a->name, "a"));
  CHECK(a->kind == ANTLR_LABEL_RULE);
  CHECK(a->target_rule == 1);
  CHECK(antlr_label_rule(add, a) == antlr_rule_child(add, 0));
  const AntlrTreeNode *mult = antlr_label_rule(add, &table->labels[1]);
  CHECK(mult == antlr_rule_child(add, 2));
  const AntlrLabelInfo *op = &antlr_node_label_table(labels, mult)->labels[1];
  CHECK(str_eq(op->name, "op"));
  CHECK(op->kind == ANTLR_LABEL_TOKEN);
  CHECK(op->target_rule == ANTLR_LABEL_NO_RULE);
  CHECK(antlr_label_token(mult, op) == antlr_leaf_symbol(antlr_rule_child(mult, 1)));
  const AntlrLabelInfo *b = &antlr_node_label_table(labels, mult)->labels[2];
  const AntlrTreeNode *parens = antlr_label_rule(mult, b);
  CHECK(parens == antlr_rule_child(mult, 2));
  const AntlrLabelInfo *x = &antlr_node_label_table(labels, parens)->labels[0];
  CHECK(antlr_label_rule(parens, x) == antlr_rule_child(parens, 1));
  antlr_session_free(session);

  input = "{ 1 }";
  session = parse("labels", 0, input, strlen(input));
  info = parsed(session);
  CHECK(info->syntax_error_count == 0);
  const AntlrLabelInfo *q = &antlr_node_label_table(labels, info->root)->labels[0];
  CHECK(str_eq(q->name, "q"));
  CHECK(antlr_label_rule(info->root, q) == NULL);
  antlr_session_free(session);

  const AntlrGrammarInfo *kinds = antlr_grammar_info(lookup("labelkinds"));
  input = "p, q, r, s : u; opt;";
  session = parse("labelkinds", 0, input, strlen(input));
  info = parsed(session);
  const AntlrTreeNode *file = info->root;
  const AntlrLabelTable *file_table = antlr_node_label_table(kinds, file);
  const AntlrLabelInfo *items = &file_table->labels[0];
  CHECK(str_eq(items->name, "items"));
  CHECK(items->kind == ANTLR_LABEL_RULE_LIST);
  CHECK(antlr_label_list_len(file, items) == 2);
  CHECK(antlr_label_list_rule(file, items, 0) == antlr_rule_child(file, 0));
  CHECK(antlr_label_list_rule(file, items, 1) == antlr_rule_child(file, 2));
  const AntlrLabelInfo *end = &file_table->labels[1];
  CHECK(antlr_token_type(antlr_label_token(file, end)) == ANTLR_TOKEN_EOF);

  const AntlrTreeNode *declare = antlr_label_list_rule(file, items, 0);
  const AntlrLabelInfo *names = &antlr_node_label_table(kinds, declare)->labels[0];
  CHECK(str_eq(names->name, "names"));
  CHECK(names->kind == ANTLR_LABEL_TOKEN_LIST);
  CHECK(antlr_label_list_len(declare, names) == 4);
  CHECK(antlr_label_list(declare, names)->cap != 0);
  CHECK(str_eq(token_text(info, input, antlr_label_list_token(declare, names, 3)), "s"));

  const AntlrTreeNode *optional = antlr_label_list_rule(file, items, 1);
  const AntlrLabelTable *optional_table = antlr_node_label_table(kinds, optional);
  CHECK(optional_table->label_count == 2);
  CHECK(antlr_label_token(optional, &optional_table->labels[0]) == NULL);
  antlr_session_free(session);
}

static void test_eof_token(void) {
  const char *input = "class a";
  AntlrSession *session = parse("keywords", 0, input, strlen(input));
  const AntlrSessionInfo *info = parsed(session);
  const AntlrTreeNode *root = info->root;
  const AntlrTreeNode *last = antlr_rule_child(root, antlr_rule_child_count(root) - 1);
  const AntlrToken *eof = antlr_leaf_symbol(last);
  CHECK(antlr_token_type(eof) == ANTLR_TOKEN_EOF);
  AntlrStr text = token_text(info, input, eof);
  CHECK(str_eq(text, "<EOF>"));
  antlr_session_free(session);
}

static void test_failures(void) {
  check_status(parse("keywords", 0, "class \xff", 7), ANTLR_STATUS_INVALID_UTF8);
  check_status(parse("keywords", 4, "x", 1), ANTLR_STATUS_INVALID_RULE);
  check_status(parse("missing", 0, "x", 1), ANTLR_STATUS_INVALID_GRAMMAR);
  check_status(parse("csv", 0, NULL, 1), ANTLR_STATUS_INVALID_INPUT);
  check_status(parse("keywords", 0, "class a boom", 12), ANTLR_STATUS_FATAL);

  AntlrSession *session = parse("keywords", 0, "class a", 7);
  CHECK(parsed(session)->syntax_error_count == 0);
  antlr_session_free(session);
}

/* The texts of the tokens before EOF, in order. */
static void check_token_texts(const AntlrSessionInfo *info, const char *input,
                              const char *expected) {
  char text[128];
  size_t len = 0;
  for (size_t index = 0; index + 1 < info->token_count; index++) {
    AntlrStr token = token_text(info, input, info->tokens[index]);
    CHECK(token.ptr != NULL);
    CHECK(len + token.len < sizeof text);
    memcpy(text + len, token.ptr, token.len);
    len += token.len;
  }
  CHECK(text_eq(text, len, expected));
}

static void test_lex_channels(void) {
  const char *input = "a, b\n";
  AntlrSession *session = lex("csv", ANTLR_LEXER_DEFAULT_MODE, input, strlen(input));
  const AntlrSessionInfo *info = lexed(session);
  CHECK(info->syntax_error_count == 0);
  CHECK(info->token_count == 6);
  for (size_t index = 0; index < info->token_count; index++) {
    const AntlrToken *token = info->tokens[index];
    CHECK(token->source == info->primary_source);
    CHECK(antlr_token_channel(token) ==
          (index == 2 ? ANTLR_TOKEN_HIDDEN_CHANNEL : ANTLR_TOKEN_DEFAULT_CHANNEL));
  }
  check_token_texts(info, input, input);
  const AntlrToken *eof = info->tokens[5];
  CHECK(eof->start == 5 && eof->stop == 4);
  CHECK(str_eq(token_text(info, input, eof), "<EOF>"));
  antlr_session_free(session);

  input = "class // note\n#pragma x\nid";
  session = lex("keywords", ANTLR_LEXER_DEFAULT_MODE, input, strlen(input));
  info = lexed(session);
  CHECK(info->token_count == 5);
  CHECK(antlr_token_channel(info->tokens[0]) == ANTLR_TOKEN_DEFAULT_CHANNEL);
  CHECK(antlr_token_channel(info->tokens[1]) == ANTLR_TOKEN_HIDDEN_CHANNEL);
  CHECK(antlr_token_channel(info->tokens[2]) == 2);
  CHECK(antlr_token_channel(info->tokens[3]) == ANTLR_TOKEN_DEFAULT_CHANNEL);
  check_token_texts(info, input, "class// note#pragma xid");
  uint32_t line = 0;
  int32_t column = -1;
  CHECK(antlr_token_location(info->tokens[3], &line, &column));
  CHECK(line == 3 && column == 0);
  antlr_session_free(session);
}

static void test_lex_modes(void) {
  const char *input = "a \"b c\" d";
  AntlrSession *session = lex("keywords", ANTLR_LEXER_DEFAULT_MODE, input, strlen(input));
  const AntlrSessionInfo *info = lexed(session);
  CHECK(info->token_count == 6);
  check_token_texts(info, input, "a\"b c\"d");
  antlr_session_free(session);

  input = "class \\n end";
  session = lex("keywords", 1, input, strlen(input));
  info = lexed(session);
  CHECK(info->syntax_error_count == 0);
  CHECK(info->token_count == 4);
  CHECK(info->tokens[1]->source != info->primary_source);
  check_token_texts(info, input, "class n end");
  antlr_session_free(session);

  check_status(lex("keywords", 2, "a", 1), ANTLR_STATUS_INVALID_MODE);
  check_status(lex("csv", 1, "a", 1), ANTLR_STATUS_INVALID_MODE);
}

static void test_lex_failures(void) {
  check_status(lex("keywords", 0, "class \xff", 7), ANTLR_STATUS_INVALID_UTF8);
  check_status(lex("missing", 0, "x", 1), ANTLR_STATUS_INVALID_GRAMMAR);
  check_status(lex("csv", 0, NULL, 1), ANTLR_STATUS_INVALID_INPUT);
  check_status(lex("keywords", 0, "class !", 7), ANTLR_STATUS_FATAL);

  AntlrSession *session = lex("keywords", 0, "class 1 a", 9);
  const AntlrSessionInfo *info = lexed(session);
  CHECK(info->token_count == 3);
  CHECK(info->syntax_error_count == 1);
  CHECK(info->syntax_errors[0].origin == ANTLR_ERROR_ORIGIN_LEXER);
  CHECK(info->syntax_errors[0].start == 6);

  AntlrSession *tree = parse("keywords", 0, "class a", 7);
  size_t len = 0;
  CHECK(antlr_node_to_string_tree(session, parsed(tree)->root, &len) == NULL);
  antlr_session_free(tree);
  antlr_session_free(session);

  session = lex("keywords", 0, NULL, 0);
  info = lexed(session);
  CHECK(info->token_count == 1);
  CHECK(info->primary_source != NULL);
  CHECK(info->tokens[0]->source == info->primary_source);
  antlr_session_free(session);
}

static void test_null_pointers(void) {
  uint32_t line = 0;
  int32_t column = 0;
  size_t len = 0;
  antlr_session_free(NULL);
  antlr_string_free(NULL, 0);
  CHECK(antlr_session_info(NULL) == NULL);
  CHECK(antlr_node_to_string_tree(NULL, NULL, &len) == NULL);
  CHECK(!antlr_token_location(NULL, &line, &column));
  CHECK(antlr_token_text_fallback(NULL, &len) == NULL);
}

int main(void) {
  test_registry();
  test_token_decode();
  test_csv_tree();
  test_error_recovery();
  test_alt_labels();
  test_element_labels();
  test_eof_token();
  test_failures();
  test_null_pointers();
  test_lex_channels();
  test_lex_modes();
  test_lex_failures();
  puts("antlr.h smoke test: ok");
  return 0;
}
