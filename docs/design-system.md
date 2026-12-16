# Application Design Specification (Design System 2.0)

This specification defines Coding Tools MCP's **floating frosted-glass left sidebar + secondary category subnav + single-screen focused pages + global search** architecture, built for reviewing AI work and tracing code changes.

## Single Visual Source of Truth

`src/styles/design-system.css` defines semantic tokens, the three-tier optical hierarchy, the left secondary navigation rail (`.ui-subnav-layout` / `.ui-subnav-rail`), Bento grids, and interactive states; `src/app.css` handles global typography and tabular figures (`tabular-nums`); `src/palette.css` defines only the six brand accent color anchors. Page `scoped` styles handle local grid constraints only.

## Information Architecture: Focused Pages, Subnav, and Global Search

- **No long vertical stacks**: each page focuses on a single topic instead of stacking unrelated areas (gateway, keys, proxy, permissions) into one tall scrollable view.
  - **App Settings** splits into 4 groups and **11 focused single-screen subpages** (Gateway & Public Tunnel, Gemini Client Setup, Service Name & Access Control, Shared Auth Secrets, FRP Server Profiles, Default Permissions & Command Allowlist, AI Instructions & Skill Sources, Network Proxy, Built-in Tunnel Components, Appearance & Startup, About & System Maintenance).
  - **Workspace Details** splits into 2 groups and **7 focused subpages** (Overview, Code Change Review, Session History Context, Runtime Diagnostic Logs + Project Info & Protection, Execution Permissions & Commands, AI Instructions & History).
  - **Dashboard Home** switches via the left sidebar across **3 focused single-screen views** (All Workspaces Matrix, Recent Dev Sessions, Transfer Usage Analytics).
- **Left Secondary Navigation Rail (`.ui-subnav-rail`)**: multi-view switching inside a primary page lives in a sticky `224px` frosted-glass left rail rather than horizontal top tabs or jump bars.
- **Global Search (`Cmd+K / Ctrl+K`)**: `src/lib/global-search.ts` and `GlobalSearchDialog.vue` provide a unified cross-page search launcher (also pinned at the top of the primary sidebar) to jump directly to any settings subpage, workspace, or workspace subview by keyword.

## 3-Tier Matte Glass Optical Budget & Concentric Corners

To balance high-contrast readability with macOS WebView memory and scroll frame rates, strictly enforce the three-tier optical budget:

- **L0 Ambient Canvas**: clean neutral base (light `#edf1f6` / dark `#101620`) layered with subtle dual brand-tinted ambient glows for comfortable long-session viewing.
- **L1 Floating Glass Island & Overlays** (`AppShell` sidebar, `GlobalSearchDialog`, `ModalDialog`, `ToastHost`): `12px` outer margin, `28px ~ 32px` radius, `backdrop-filter: blur(26~30px) saturate(145~150%)`, and a `1px` top specular highlight.
- **L2 Bento Matte Cards & Subnav Rail** (`GlassCard`, `.ui-subnav-rail`): `28px` radius, restrained translucent matte fill with `blur(20px)`, supporting `default`, `focal` (subtle focal gradient), and `subtle` variants.
- **L3 Zero-Blur Specular Insets** (`.ui-inset`, `.ui-disclosure`, list rows, code blocks): `18px` radius (`14px` for controls and rows), **no nested `backdrop-filter`**, ensuring smooth 120fps scrolling on long lists and lower GPU memory usage.
- **L4 Pill Controls** (`SegmentedControl`, `BaseButton`, `StatusPill`): `999px` radius with subtle press scaling and crisp active highlights.

## Typography & Responsive Bento Grid

- Page title `24~28px / -0.03em`, Bento section title `16.5px`, body & standard controls `14px`, helper text `12~12.5px`; ports, durations, counts, and version numbers use `tabular-nums`.
- At `>=1000px` content width, use the left subnav rail + focused content pane (`.ui-subnav-layout`) and asymmetric two-column Bento grid (`.ui-bento-grid`); below `1000px`, collapse smoothly to a single column via container queries (`@container`).

## Status Terminology & Hot Reload UX

- A single `ui-model` module defines consistent English status labels.
- Saving global connection, auth mode, MCP service name, or shared secrets prefers in-memory hot reload or smooth on-demand reload, with clear live status feedback in the UI.

In development, `/dev/ui` serves the component gallery reference page; it is not registered in production.
