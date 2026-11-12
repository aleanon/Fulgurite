# M91 (R-l-27): the book's selector table listed six terms while
# `parse_selector` took eight -- `%k` and `~=text` were never added. A
# sigil the parser strips with no term in the table is named, and `~text`
# does not stand in for `~=text`.
CHECK='./scripts/check_agent_methods.sh'
EXPECT='agent-methods: selector sigils: .*missing: \[~=\]'
plant() {
    drop_lines book/src/agent.md '| `~=text` |'
}
