# Learn and Assistant

FormPortal teaches itself and the Form apps with tutorials you follow step by step, suggests what to do next on Home, files notices by kind, and lets your own agent answer questions about your apps. Everything stays on your computer; there is no account.

## Tutorials

FormPortal's six tutorials ship inside it (`core/data/learn-portal.json`). The Form apps' tutorials come from `learn.json` beside the catalogue (in the same folder as `apps.json`, so `https://dl.formai.tools/catalog/learn.json` once published there, or `FORMPORTAL_LEARN`), with a detached Ed25519 signature `learn.json.sig` made with the catalogue's key. When an organisation locks the catalogue, the tutorial index follows it.
```json
{
  "format": "formai-learn",
  "format_version": 1,
  "generated": "2026-10-12T00:00:00Z",
  "tutorials": [
    {
      "id": "formcut-first-cut",
      "product": "formcut",
      "title": "Make your first cut",
      "summary": "Import a clip, trim it and export.",
      "minutes": 5,
      "level": "beginner",
      "steps": [
        { "title": "Import a clip", "body": "...", "route": null, "url": "https://..." }
      ]
    }
  ]
}
```

`level` is `beginner`, `intermediate` or `advanced`. A step's `route` names a FormPortal screen (Go there); `url` opens in the browser. Entries with product `formportal`, or with the id of one of FormPortal's own, are ignored.

Progress is `learn-progress.json` in FormPortal's folder: the finished steps of each tutorial. Start again clears one tutorial.

## Suggested for you

The end of Home shows up to three suggestions, worked out on this computer from what is installed, your tutorial progress and your projects folders: the next step of a tutorial you started (or a tutorial for an app you have), choosing a projects folder when there is none, and an app you could install from the same part of the family as yours.

## Notice categories

Every notice is filed under Updates, Installs, Files and library, Agents, Learning or FormPortal. The bell shows one kind at a time. Preferences, General chooses which kinds pop up; the rest only go to the bell. Failures always pop up. The choice is `quiet` in `preferences.json`.

## Ask your agent

The speech bubble in the top bar (or Help > Ask your agent...) asks Claude Code, Codex, OpenCode, Cursor's agent, Antigravity (Google's `agy` program) or Grok Build (xAI's `grok` program), whichever is on this computer, one question; those not found are listed under Not found with the line that installs each. FormPortal starts it with its own account and with FormPortal's reading server attached:

- Claude Code: `claude -p --mcp-config FILE --strict-mcp-config --append-system-prompt-file FILE --allowedTools mcp__formportal__status ...`, only the reading tools allowed. The question goes in on standard input, which `claude -p` reads, and the server entry and FormPortal's note are private files (readable by you only), so neither is on the command line.
- Codex: `codex exec --sandbox read-only ... -` with FormPortal's server added by `-c mcp_servers.formportal...` (values as TOML literal strings, without double quotes); the `-` makes Codex read the question from standard input.
- Cursor's agent: `cursor-agent -p --output-format text --approve-mcps QUESTION`, with FormPortal's server in `.cursor/mcp.json` in the question's own folder.
- Antigravity: `agy -p QUESTION --output-format text`, with FormPortal's server in `.agents/mcp_config.json` in the question's own folder. Antigravity asks the person before it uses a tool it has no rule for, and a run with no terminal cannot ask, so it may answer without reading FormPortal until the person has allowed the tools inside Antigravity. FormPortal never passes a flag that skips that question.
- OpenCode: started in the question's own folder with FormPortal's reading server in a private `opencode.json` (`opencode_plan` in `core/src/assistant.rs`).
- Grok Build: `grok --no-auto-update --trust --output-format plain --permission-mode dontAsk --prompt-file FILE --allow MCPTool(formportal__status) ...`, with FormPortal's server in `.mcp.json` in the question's own folder (Grok Build reads a project's `.mcp.json`). Grok's headless mode does not read the question from standard input, so the question goes in a private file (readable by you only) beside it. Only the reading tools are allowed and every other tool is refused without asking; `--trust` trusts only that folder, which holds nothing but FormPortal's two files.

The server is `FormPortal mcp --read-only` (or `formportal mcp --read-only` from the command line): it lists only the tools annotated read-only and refuses the rest, so an answer can describe what to install but never install it. An agent that does not answer within 240 seconds is stopped.

On Windows an agent installed with npm, pnpm or bun is a `.cmd` file, which Windows runs through the command interpreter (cmd.exe), and that would change or act on parts of a question. FormPortal starts such a program as the node or bun script it names, with every word passed as it is. Any other `.cmd` or `.bat` is started only when no word holds a character the command interpreter acts on; for Cursor's agent and Antigravity, whose question is a word, the question then goes in on standard input instead, and only when that is not possible either does the window say the agent was not started and why. From the command line: `formportal ask "QUESTION" [--client claude|codex|cursor|antigravity|grok]`.

## Ask the community

Every app's help links, on Learn and on its page, include Ask the community, which opens the Discussions of its repository in the browser.

## Where to reach it

- Interface: Learn in the sidebar; Suggested for you on Home; the bell; Ask your agent in the top bar.
- Command line: `formportal learn [PRODUCT]`, `learn-step ID --step N [--done false]`, `learn-reset ID`, `ask "QUESTION"`.
- MCP: `learn`, `learn_progress`.
