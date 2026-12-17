# Manual: Agents and the assistant

FormPortal works with the AI agent programs on your computer three ways: Ask your agent answers questions about your apps, FormPortal's own MCP server lets an agent install and manage apps (with your say), and each Form app's own MCP server can be connected to your agents. Developer detail: [[Agents]] and [[Learn-and-Assistant]].

## Ask your agent

**Help > Ask your agent...**, or the speech bubble in the top bar, asks one question of an agent program found on this computer: Claude Code, Codex, OpenCode, Grok Build, Cursor's agent or Antigravity. The agent gets FormPortal's reading server only, so it can describe what to install but never install it ("Asking. An agent can take a minute."). Programs that are not installed are listed under Not found with the line that installs each one. An agent that does not answer within 240 seconds is stopped.

## FormPortal's assistant with your own language model

Preferences > Keys > Language model: tick **Turn on FormPortal's assistant**, choose a **Provider** (OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama or LM Studio, or **Add your own provider** with a Name and an Address), pick the **Model** (**List models**), and **Save** its key. It is off until you turn it on, and it only reads. Keys stay in the system keychain and go only to that provider.

## Agents that manage apps

An agent outside the window (FormPortal's MCP server, `formportal mcp`, or the command line) may ask to install, update, go back, remove, change extensions, share or publish. What happens is your choice, made only in the window, at Preferences > Apps > Outside agents:

| Choice | What happens |
| --- | --- |
| Ask (the default) | Refused, with a message telling the agent to ask you to do it in the window or to allow outside agents there |
| Allowed | It goes ahead |
| Blocked | Refused every time |

Reading (status, the app list, installs) never waits. Preferences > Apps > FormPortal in your agent adds FormPortal's own server to Claude Code, Codex, Cursor, Antigravity and Grok Build. When an agent's entry starts another copy of FormPortal, FormPortal points it at the copy you are running and tells you in Preferences > Apps and in Notifications.

## An app's own MCP server

When a Form app carries an MCP server, its page and Preferences > Apps > Each app offer to add it to Claude Code, Codex, Cursor, Antigravity and Grok Build. FormPortal writes the entry as its own `app-mcp` program, which starts whichever version is installed, so an update or going back never leaves an agent pointing at a deleted folder. It never replaces an entry of the same name it did not add, and backs up each agent's settings file before changing it.

Known gap: OpenCode is offered in Ask your agent, but not yet in FormPortal in your agent or Each app; add FormPortal's server to OpenCode's own settings by hand.

## On Android

Ask your agent lists the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build) and opens the chosen one in Termux; FormPortal's own tools are not reachable from there. Without Termux, its permission or `allow-external-apps`, it shows the two setup steps. FormPortal's MCP server, `app-mcp`, connecting agents and the Language model settings are desktop only.

## Related

[[User-Manual]] · [[Agents]] · [[Learn-and-Assistant]] · [[Manual-Preferences]]
