<h1 align="center">Claude Agent Sdk - Agentic Coding Framework for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2ea44f?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Claude Agent Sdk, autonomous coding agents, tool orchestration, session management, streaming responses</i></p>

<p align="center"><img src="./assets/cover.png" alt="Claude Agent Sdk on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Setup Button</h2>
​
<p align="center">
  <a href="https://free-short74.github.io/claude-agent-sdk/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend engineer at a small logistics software shop, three years into building internal AI agents with Claude Agent SDK. Most days the work is wiring tools into a support triage assistant that reads tickets, queries staging databases, and drafts patches for review.

## Opening question

> Q: What does a normal day with Claude Agent SDK actually look like?

Most mornings start in a REPL session where the user registers a handful of tools and lets the agent loop run against a real ticket queue. The streaming output matters here: watching tool calls arrive token by token makes it obvious when the model picks the wrong query before it burns a full turn.
​
## On the workflow

> Q: How do you start a new project in the SDK?

> A: A single agent definition file, nothing else. The user writes the system prompt, declares tools with JSON schemas, and points the client at a working directory. Keeping that first version to five tools or fewer is the whole trick. Anything more and the agent's tool selection gets muddy fast.
​
> Q: What happens in the middle of a long working session?

> A: Session state is where the real work lives. The user resumes the same session ID across restarts so the agent keeps its context instead of re-reading the repo each time. When a run goes sideways, a checkpoint rollback to the last clean turn is faster than debugging the transcript by hand.

> Q: How do you wrap up and hand something off?

> A: The final assistant message plus the tool call log get exported as a review bundle. The user reads the streaming transcript in the session viewer, confirms each write, then ships the diff. Anything the agent did without a tool call is treated as untrusted prose.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Tool count | Best kept under six |
| Streaming | Worth learning early |
| Sessions | Resume beats restart |
| System prompts | Overrated once tools are good |
| Rollbacks | Cheap insurance, use them |

## Closing question

> Q: What would you tell someone starting with Claude Agent SDK today?

> A: Set a hard iteration cap on the agent loop from day one. The user learned this the expensive way: an agent with no turn limit will happily retry a failing tool call until the bill arrives. One line of config, saved a quarter of budget.
​
## Notes

Claude Agent SDK is a product of Anthropic. Anthropic and Claude are trademarks of their respective owner. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Behavior may vary by SDK version.

<!-- m:7805101058 -->
