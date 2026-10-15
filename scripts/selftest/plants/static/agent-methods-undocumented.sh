# M48/T48.14 (R13-F11): a method the agent answers that the skill's
# "Methods that exist" paragraph omits must be named as missing.
# (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_agent_methods.sh'
EXPECT='agent-methods: skill: missing: \[[^]]*ui\.regionHash'
plant() {
    replace .claude/skills/verifying-apps/SKILL.md '`ui.regionHash` ' ''
}
