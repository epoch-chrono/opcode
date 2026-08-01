# Graph Report - .  (2026-08-01)

## Corpus Check
- 229 files · ~179,307 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1616 nodes · 4184 edges · 106 communities (68 shown, 38 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 26 edges (avg confidence: 0.75)
- Token cost: 237,451 input · 0 output

## Community Hubs (Navigation)
- Checkpoint State Tracking
- Agent Database Layer
- Checkpoint Data Model
- Prompt Queue & Hooks UI
- Agents & Consent UI
- Agent Execution Views
- Analytics Event Schema
- MCP Server UI
- Tauri Capability Permissions
- Process Registry
- Checkpoint Settings UI
- Checkpoint Manager
- Agent Runs & Timeline UI
- MCP Backend Commands
- CC Agents Catalogue
- Web API Response Layer
- npm Runtime Dependencies
- App Analytics Hooks
- Session List UI
- App Root & Error Boundary
- CI Workflow Guardrails
- SQLite Storage Commands
- Usage & Cost Metrics
- Web Server Core
- TypeScript Config
- Agent UI Entry Points
- Hooks Editor
- Claude Binary Discovery
- Stream Message Widgets
- Analytics Service
- Slash Commands Backend
- Web Auth Middleware
- App Shell Views
- Project List UI
- npm Dev Dependencies
- Analytics Consent Manager
- Resource Monitor
- Tab Context
- Web Security Decisions
- File Picker
- Diff Widgets
- Package Manifest
- Session Props & API Client
- Bash Widget Variants
- npm Build Scripts
- Claude Messages Hook
- Tauri FS Permissions
- Coordinate Types
- Tauri Security Config
- Vite & TS Node Config
- Theme Context
- Tauri Build Config
- React UI Helpers
- App Icon Assets
- Session Persistence
- Web Server Bootstrap
- Bundle Metadata
- Linux Bundle Deps
- Message List Demo
- Titlebar & Tooltip
- Link Detection
- macOS Entitlements
- Bundle Targets
- FS Scope Plugin
- API Call Hook
- Web CLI Entrypoint
- Claude Action Workflows (disabled)
- Token Counter
- Radio Group Component
- cva Dependency
- Tauri IPC & Security Scope
- date-fns Dependency
- html2canvas Dependency
- App Entry Shell
- lucide-react Dependency
- posthog-js Dependency
- Radix Dialog
- Radix Dropdown Menu
- Radix Label
- Radix Popover
- Radix Switch
- Radix Tabs
- Radix Toast
- react-dom Dependency
- react-hook-form Dependency
- react-syntax-highlighter Dependency
- recharts Dependency
- tailwind-merge Dependency
- Tailwind CLI
- Tailwind Vite Plugin
- TanStack Virtual
- Tauri Dialog Plugin
- Tauri Shell Plugin
- diff Types
- Syntax Highlighter Types
- Markdown Editor Dependency
- zustand Dependency
- Version Bump Script
- Dependency Advisories Cleared
- web-lan Command
- Release Injection Fix

## God Nodes (most connected - your core abstractions)
1. `cn()` - 122 edges
2. `Button` - 48 edges
3. `api` - 45 edges
4. `AgentDb` - 38 edges
5. `permissions` - 33 edges
6. `CheckpointState` - 33 edges
7. `Card` - 33 edges
8. `CheckpointManager` - 32 edges
9. `useTrackEvent()` - 27 edges
10. `ProcessRegistry` - 26 edges

## Surprising Connections (you probably didn't know these)
- `Missing claude-cancelled event parity with Tauri desktop app` --conceptually_related_to--> `execute_claude_command()`  [INFERRED]
  web_server.design.md → src-tauri/src/web_server.rs
- `CC Agents feature (README)` --semantically_similar_to--> `cc_agents/README.md — CC Agents Guide`  [INFERRED] [semantically similar]
  README.md → cc_agents/README.md
- `Security Scanner CC Agent (SAST sub-agents: STRIDE, OWASP Top 10, CWE)` --semantically_similar_to--> `ADR-0003 — Security guardrails: pre-commit, two CI layers, documented exceptions`  [INFERRED] [semantically similar]
  cc_agents/README.md → docs/adr/0003-security-guardrails.md
- `web_server.design.md security model section (token, same-origin, loopback, permission prompts)` --semantically_similar_to--> `ADR-0002 — Web-server mode: token, same-origin, loopback by default`  [INFERRED] [semantically similar]
  web_server.design.md → docs/adr/0002-web-server-security-model.md
- `web_server.design.md — Web server design & security notes` --references--> `find_claude_binary_web()`  [EXTRACTED]
  web_server.design.md → src-tauri/src/web_server.rs

## Import Cycles
- 2-file cycle: `src/lib/analytics/index.ts -> src/lib/analytics/resourceMonitor.ts -> src/lib/analytics/index.ts`

## Hyperedges (group relationships)
- **Defense-in-Depth CI Security Gates** — github_workflows_security_workflow, github_workflows_quality_gates_workflow, pre_commit_config_hooks, github_dependabot_config [INFERRED 0.85]
- **macOS Release Build Pipeline (signed vs unsigned coverage)** — github_workflows_release_workflow, github_workflows_build_macos_workflow, github_workflows_build_test_workflow [EXTRACTED 0.90]
- **Workflows Gating Pull Requests** — github_workflows_pr_check_workflow, github_workflows_quality_gates_workflow, github_workflows_build_test_workflow, github_workflows_security_workflow [INFERRED 0.85]
- **TechDocs ADR documentation system** — docs_adr_0001_record_decisions_as_adrs_adr_0001, docs_adr_0002_web_server_security_model_adr_0002, docs_adr_0003_security_guardrails_adr_0003, mkdocs_mkdocs, docs_index_docs_index [EXTRACTED 1.00]
- **Cross-document security guardrail rules (no --no-verify, gitleaks exact-string allowlist, osv expiry)** — claude_claude, contributing_contributing, docs_adr_0003_security_guardrails_adr_0003, security_security [INFERRED 0.85]
- **Web-server mode hardening narrative (token, same-origin, loopback)** — changelog_changelog, docs_adr_0002_web_server_security_model_adr_0002, security_security, web_server_design_web_server_design, claude_claude [INFERRED 0.85]

## Communities (106 total, 38 thin omitted)

### Community 0 - "Checkpoint State Tracking"
Cohesion: 0.06
Nodes (98): CheckpointDiff, ProcessInfo, CheckpointState, Arc, HashMap, Option, PathBuf, Result (+90 more)

### Community 1 - "Agent Database Layer"
Cohesion: 0.10
Nodes (67): SqliteResult, Agent, AgentData, AgentDb, AgentExport, AgentRun, AgentRunMetrics, AgentRunWithMetrics (+59 more)

### Community 2 - "Checkpoint Data Model"
Cohesion: 0.08
Nodes (36): CheckpointMetadata, FileDiff, Checkpoint, CheckpointDiff, CheckpointMetadata, CheckpointPaths, CheckpointResult, CheckpointStrategy (+28 more)

### Community 3 - "Prompt Queue & Hooks UI"
Cohesion: 0.07
Nodes (44): PromptQueue, PromptQueueProps, QueuedPrompt, ClaudeVersionSelector(), ClaudeVersionSelectorProps, EditableHookMatcher, EVENT_INFO, ProxySettings (+36 more)

### Community 4 - "Agents & Consent UI"
Cohesion: 0.08
Nodes (40): AgentExecutionProps, AgentsModalProps, AnalyticsConsentBanner(), AnalyticsConsentBannerProps, AnalyticsConsentProps, AgentIconName, CCAgentsProps, ClaudeBinaryDialogProps (+32 more)

### Community 5 - "Agent Execution Views"
Cohesion: 0.11
Nodes (28): AgentRunOutputViewerProps, AgentRunViewProps, AGENT_ICONS, SessionHeaderProps, ErrorBoundary, ErrorBoundaryProps, ErrorBoundaryState, ExecutionControlBar() (+20 more)

### Community 6 - "Analytics Event Schema"
Cohesion: 0.09
Nodes (43): ANALYTICS_EVENTS, AgentErrorProperties, AgentProgressProperties, AgentProperties, AgentStartedProperties, AIInteractionProperties, APIErrorProperties, CheckpointCreatedProperties (+35 more)

### Community 7 - "MCP Server UI"
Cohesion: 0.10
Nodes (30): EnvironmentVariable, MCPAddServer(), MCPAddServerProps, MCPImportExport(), MCPImportExportProps, TODO: Implement export functionality, MCPManagerProps, MCPServerList() (+22 more)

### Community 8 - "Tauri Capability Permissions"
Cohesion: 0.05
Nodes (38): clipboard-manager:default, core:default, core:window:allow-close, core:window:allow-is-maximized, core:window:allow-maximize, core:window:allow-minimize, core:window:allow-start-dragging, core:window:allow-unmaximize (+30 more)

### Community 9 - "Process Registry"
Cohesion: 0.15
Nodes (16): ProcessHandle, ProcessInfo, ProcessRegistry, ProcessType, Arc, Child, DateTime, Default (+8 more)

### Community 10 - "Checkpoint Settings UI"
Cohesion: 0.09
Nodes (29): CheckpointSettings(), CheckpointSettingsProps, MessageList, SessionHeader, Checkpoint, useCheckpoints(), UseCheckpointsOptions, IMPORTANT: Set claudeSessionId before reconnecting (+21 more)

### Community 11 - "Checkpoint Manager"
Cohesion: 0.13
Nodes (18): CheckpointManager, Arc, Checkpoint, CheckpointResult, CheckpointStrategy, DateTime, FileSnapshot, Option (+10 more)

### Community 12 - "Agent Runs & Timeline UI"
Cohesion: 0.07
Nodes (30): AgentRunsListProps, AgentPreview, TimelineNavigator(), TimelineNavigatorProps, AddServerResult, AgentExport, AgentRunMetrics, AgentRunWithMetrics (+22 more)

### Community 13 - "MCP Backend Commands"
Cohesion: 0.21
Nodes (32): ImportServerResult, MCPServerConfig, ServerStatus, AddServerResult, create_command_with_env(), execute_claude_mcp_command(), find_claude_binary(), ImportResult (+24 more)

### Community 14 - "CC Agents Catalogue"
Cohesion: 0.09
Nodes (30): cc_agents/README.md — CC Agents Guide, CCAgents.tsx — agent management UI, CreateAgent.tsx — agent creation form, Git Commit Bot CC Agent, GitHubAgentBrowser.tsx — GitHub agent import UI, .opcode.json agent export/import format, Security Scanner CC Agent (SAST sub-agents: STRIDE, OWASP Top 10, CWE), Unit Tests Bot CC Agent (+22 more)

### Community 15 - "Web API Response Layer"
Cohesion: 0.20
Nodes (28): Json, Project, Session, ApiResponse, ApiResponse<T>, check_claude_version(), continue_claude_code(), execute_claude_code() (+20 more)

### Community 16 - "npm Runtime Dependencies"
Cohesion: 0.07
Nodes (29): ansi-to-html, clsx, framer-motion, @hookform/resolvers, dependencies, ansi-to-html, clsx, framer-motion (+21 more)

### Community 17 - "App Analytics Hooks"
Cohesion: 0.14
Nodes (25): AppContent(), AgentExecution(), ClaudeCodeSession(), getCommandIcon(), SlashCommandPicker(), TAB_SCREEN_NAMES, useAIInteractionTracking(), useAnalytics() (+17 more)

### Community 18 - "Session List UI"
Cohesion: 0.13
Nodes (22): ClaudeFileEditorProps, ClaudeMemoriesDropdown(), ClaudeMemoriesDropdownProps, SessionCard, SessionList, SessionListProps, SessionList(), SessionListProps (+14 more)

### Community 19 - "App Root & Error Boundary"
Cohesion: 0.10
Nodes (17): App(), AnalyticsErrorBoundary, Props, State, DEFAULT_THRESHOLDS, PerformanceThresholds, useAsyncPerformanceTracker(), usePerformanceMonitor() (+9 more)

### Community 20 - "CI Workflow Guardrails"
Cohesion: 0.10
Nodes (27): actionlint Self-Hosted Runner Config, macOS-13 Hosted Runner Retirement Breakage, Dependabot bun.lock Blind Spot, Dependabot Update Configuration, ADR-for-Fork-Divergence Convention, PR Template Conventions, Build Linux Workflow, macOS Signed Build Not Triggered On Push (+19 more)

### Community 21 - "SQLite Storage Commands"
Cohesion: 0.21
Nodes (25): ColumnInfo, JsonValue, Map, ColumnInfo, is_valid_table_name(), json_to_sql_value(), QueryResult, AppHandle (+17 more)

### Community 22 - "Usage & Cost Metrics"
Cohesion: 0.21
Nodes (25): DailyUsage, HashSet, ModelUsage, ProjectUsage, calculate_cost(), DailyUsage, get_all_usage_entries(), get_earliest_timestamp() (+17 more)

### Community 23 - "Web Server Core"
Cohesion: 0.19
Nodes (21): Html, Sender, AppState, claude_stream_args(), claude_websocket_handler(), continue_claude_command(), execute_claude_command(), find_claude_binary_web() (+13 more)

### Community 24 - "TypeScript Config"
Cohesion: 0.08
Nodes (24): DOM, DOM.Iterable, ES2020, src, compilerOptions, allowImportingTsExtensions, baseUrl, isolatedModules (+16 more)

### Community 25 - "Agent UI Entry Points"
Cohesion: 0.13
Nodes (19): AgentRunOutputViewer(), AgentRunView(), Agents(), AgentsModal(), AppContent(), ClaudeBinaryDialog(), NFOCredits(), RunningClaudeSessions() (+11 more)

### Community 26 - "Hooks Editor"
Cohesion: 0.14
Nodes (15): EditableHookCommand, HooksEditor(), HooksEditorProps, HooksManager, ClaudeSettingsWithHooks, HOOK_TEMPLATES, HookCommand, HookEvent (+7 more)

### Community 27 - "Claude Binary Discovery"
Cohesion: 0.25
Nodes (21): Ordering, ClaudeInstallation, compare_versions(), create_command_with_env(), discover_claude_installations(), discover_system_installations(), extract_version_from_output(), find_claude_binary() (+13 more)

### Community 28 - "Stream Message Widgets"
Cohesion: 0.22
Nodes (20): BashWidget(), CommandWidget(), GlobWidget(), GrepWidget(), LSResultWidget(), LSWidget(), MultiEditResultWidget(), ReadWidget() (+12 more)

### Community 30 - "Slash Commands Backend"
Cohesion: 0.37
Nodes (18): CommandFrontmatter, create_default_commands(), extract_command_info(), find_markdown_files(), load_command_from_file(), parse_markdown_with_frontmatter(), remove_empty_dirs(), Option (+10 more)

### Community 31 - "Web Auth Middleware"
Cohesion: 0.16
Nodes (18): AxumState, HeaderMap, Next, Request, Response, auth_middleware(), claude_websocket(), ClaudeExecutionRequest (+10 more)

### Community 32 - "App Shell Views"
Cohesion: 0.12
Nodes (14): View, CCAgents(), ClaudeFileEditor(), MarkdownEditor(), MCPManager(), ProjectSettings(), StartupIntro(), UsageDashboard() (+6 more)

### Community 33 - "Project List UI"
Cohesion: 0.14
Nodes (16): getDisplayPath(), getProjectName(), ProjectList(), ProjectListProps, ProjectSettingsProps, AgentExecution, AgentRunOutputViewer, Agents (+8 more)

### Community 34 - "npm Dev Dependencies"
Cohesion: 0.12
Nodes (17): devDependencies, sharp, @tauri-apps/cli, @types/node, @types/react, @types/react-dom, typescript, vite (+9 more)

### Community 37 - "Tab Context"
Cohesion: 0.23
Nodes (7): TabPanelProps, Tab, TabContext, TabContextType, TabProvider(), SerializedTab, TabPersistenceService

### Community 38 - "Web Security Decisions"
Cohesion: 0.15
Nodes (15): --dangerously-skip-permissions opt-in flag, 'Not a vulnerability' clarifications (--host 0.0.0.0, --dangerously-skip-permissions), useClaudeMessages.ts — alternative message-handling hook, ClaudeCodeSession.tsx — main session component, src/lib/apiAdapter.ts — WebSocket client & Tauri/web mode split, cancel_claude_execution(), execute_claude_task() — real Claude CLI test helper, TESTS_COMPLETE.md — Rust test suite (58 passing, real Claude execution) (+7 more)

### Community 39 - "File Picker"
Cohesion: 0.17
Nodes (11): FilePicker(), FilePickerProps, formatFileSize(), getFileIcon(), globalDirectoryCache, globalSearchCache, FilePicker, FilePickerProps (+3 more)

### Community 40 - "Diff Widgets"
Cohesion: 0.27
Nodes (13): diff, diff, StreamMessageComponent(), EditResultWidget(), EditWidget(), getLanguage(), MCPWidget(), MultiEditWidget() (+5 more)

### Community 41 - "Package Manifest"
Cohesion: 0.14
Nodes (13): @esbuild/linux-x64, license, name, optionalDependencies, @esbuild/linux-x64, @rollup/rollup-linux-x64-gnu, private, trustedDependencies (+5 more)

### Community 42 - "Session Props & API Client"
Cohesion: 0.15
Nodes (11): ClaudeCodeSessionProps, ClaudeCodeSessionProps, RunningClaudeSessionsProps, src/lib/api.ts — API client (method names diverge from stores), Session, SessionRestoreData, agentStore.ts — Zustand agent store, Stores are example implementations not yet matching lib/api.ts (+3 more)

### Community 43 - "Bash Widget Variants"
Cohesion: 0.18
Nodes (9): BashWidget(), BashWidgetProps, TODO: Add these widgets as they are implemented, LSResultWidget(), LSResultWidgetProps, LSWidget(), LSWidgetProps, TodoWidget() (+1 more)

### Community 44 - "npm Build Scripts"
Cohesion: 0.15
Nodes (13): scripts, build, build:dmg, build:executables, build:executables:current, build:executables:linux, build:executables:macos, build:executables:windows (+5 more)

### Community 45 - "Claude Messages Hook"
Cohesion: 0.26
Nodes (10): useClaudeMessages(), UseClaudeMessagesOptions, apiCall(), ApiResponse, detectEnvironment(), getEnvironmentInfo(), handleStreamingCommand(), initializeWebMode() (+2 more)

### Community 46 - "Tauri FS Permissions"
Cohesion: 0.20
Nodes (10): copyFile, createDir, exists, readDir, readFile, removeDir, removeFile, renameFile (+2 more)

### Community 47 - "Coordinate Types"
Cohesion: 0.20
Nodes (10): x, y, x, y, applicationFolderPosition, appPosition, windowSize, dmg (+2 more)

### Community 48 - "Tauri Security Config"
Cohesion: 0.22
Nodes (9): **, app, macOSPrivateApi, security, windows, enable, scope, assetProtocol (+1 more)

### Community 49 - "Vite & TS Node Config"
Cohesion: 0.22
Nodes (8): vite.config.ts, compilerOptions, allowSyntheticDefaultImports, composite, module, moduleResolution, skipLibCheck, include

### Community 50 - "Theme Context"
Cohesion: 0.25
Nodes (7): CustomThemeColors, DEFAULT_CUSTOM_COLORS, ThemeContext, ThemeContextType, ThemeMode, ThemeProvider(), claudeSyntaxTheme

### Community 51 - "Tauri Build Config"
Cohesion: 0.22
Nodes (8): build, beforeBuildCommand, beforeDevCommand, frontendDist, identifier, productName, $schema, version

### Community 52 - "React UI Helpers"
Cohesion: 0.25
Nodes (8): react, react, AgentRunsList(), FloatingPromptInputInner(), MODELS, THINKING_MODES, Settings(), TabPanel()

### Community 53 - "App Icon Assets"
Cohesion: 0.25
Nodes (8): icons/128x128@2x.png, icons/128x128.png, icons/32x32.png, icons/64x64.png, icons/icon.icns, icons/icon.ico, icons/icon.png, icon

### Community 55 - "Web Server Bootstrap"
Cohesion: 0.36
Nodes (7): create_web_server(), Box, Default, Error, start_web_mode(), web_server_defaults_to_loopback_without_skipping_permissions(), WebServerConfig

### Community 56 - "Bundle Metadata"
Cohesion: 0.25
Nodes (8): bundle, active, category, copyright, externalBin, longDescription, resources, shortDescription

### Community 57 - "Linux Bundle Deps"
Cohesion: 0.29
Nodes (7): libgtk-3-0, libwebkit2gtk-4.1-0, bundleMediaFramework, linux, depends, appimage, deb

### Community 58 - "Message List Demo"
Cohesion: 0.38
Nodes (4): ClaudeStreamMessage, MessageListProps, StreamMessage, StreamMessageProps

### Community 59 - "Titlebar & Tooltip"
Cohesion: 0.33
Nodes (5): CustomTitlebar(), CustomTitlebarProps, TooltipContent, TooltipSimple(), TooltipSimpleProps

### Community 60 - "Link Detection"
Cohesion: 0.43
Nodes (5): CommandOutputWidget(), DetectedLink, detectLinks(), getFirstLink(), makeLinksClickable()

### Community 61 - "macOS Entitlements"
Cohesion: 0.29
Nodes (7): macOS, entitlements, exceptionDomain, frameworks, minimumSystemVersion, providerShortName, signingIdentity

### Community 62 - "Bundle Targets"
Cohesion: 0.33
Nodes (6): app, appimage, deb, dmg, rpm, targets

### Community 63 - "FS Scope Plugin"
Cohesion: 0.33
Nodes (6): $HOME/**, scope, plugins, fs, shell, open

### Community 64 - "API Call Hook"
Cohesion: 0.33
Nodes (5): ApiCallOptions, ApiCallState, TODO: Implement toast notification, TODO: Implement toast notification, useApiCall()

### Community 65 - "Web CLI Entrypoint"
Cohesion: 0.40
Nodes (3): Args, Option, String

### Community 66 - "Claude Action Workflows (disabled)"
Cohesion: 0.50
Nodes (4): anthropics/claude-code-action@v1, Claude Review Disabled: No API Key / Cost, Claude Code Review Workflow (disabled), Claude Code Workflow (@claude mention trigger)

## Ambiguous Edges - Review These
- `README still attributes project to getAsterisk/upstream while CONTRIBUTING/SECURITY point to epoch-chrono` → `SECURITY.md — Security Policy`  [AMBIGUOUS]
  README.md · relation: conceptually_related_to
- `ADR-0002 — Web-server mode: token, same-origin, loopback by default` → `'Security Notes' section contradicts the security model (says CORS allows all origins, skip-permissions always on)`  [AMBIGUOUS]
  web_server.design.md · relation: conceptually_related_to

## Knowledge Gaps
- **371 isolated node(s):** `name`, `private`, `version`, `license`, `type` (+366 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **38 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **What is the exact relationship between `README still attributes project to getAsterisk/upstream while CONTRIBUTING/SECURITY point to epoch-chrono` and `SECURITY.md — Security Policy`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._
- **What is the exact relationship between `ADR-0002 — Web-server mode: token, same-origin, loopback by default` and `'Security Notes' section contradicts the security model (says CORS allows all origins, skip-permissions always on)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._
- **Why does `dependencies` connect `npm Runtime Dependencies` to `Diff Widgets`, `Package Manifest`, `React UI Helpers`, `cva Dependency`, `date-fns Dependency`, `html2canvas Dependency`, `lucide-react Dependency`, `posthog-js Dependency`, `Radix Dialog`, `Radix Dropdown Menu`, `Radix Label`, `Radix Popover`, `Radix Switch`, `Radix Tabs`, `Radix Toast`, `react-dom Dependency`, `react-hook-form Dependency`, `react-syntax-highlighter Dependency`, `recharts Dependency`, `tailwind-merge Dependency`, `Tailwind CLI`, `Tailwind Vite Plugin`, `TanStack Virtual`, `Tauri Dialog Plugin`, `Tauri Shell Plugin`, `diff Types`, `Syntax Highlighter Types`, `Markdown Editor Dependency`, `zustand Dependency`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Why does `react` connect `React UI Helpers` to `Agent Execution Views`, `Agent Runs & Timeline UI`, `npm Runtime Dependencies`, `App Analytics Hooks`, `Session List UI`, `Hooks Editor`, `Link Detection`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Why does `cn()` connect `Stream Message Widgets` to `Prompt Queue & Hooks UI`, `Agents & Consent UI`, `Agent Execution Views`, `MCP Server UI`, `Checkpoint Settings UI`, `Agent Runs & Timeline UI`, `App Analytics Hooks`, `Session List UI`, `Agent UI Entry Points`, `Hooks Editor`, `App Shell Views`, `Project List UI`, `File Picker`, `Diff Widgets`, `Bash Widget Variants`, `React UI Helpers`, `Message List Demo`, `Titlebar & Tooltip`, `Token Counter`, `Radio Group Component`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **What connects `name`, `private`, `version` to the rest of the system?**
  _371 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Checkpoint State Tracking` be split into smaller, more focused modules?**
  _Cohesion score 0.05720606826801517 - nodes in this community are weakly interconnected._
