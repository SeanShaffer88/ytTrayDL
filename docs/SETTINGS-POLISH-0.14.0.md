# Settings Polish — 0.14.0

> Historical candidate contract. The current Settings UI has Everyday and
> Advanced views; see the [user guide](USER-GUIDE.md). The results below do not
> qualify the revised UI.

Settings uses the main window's existing FluentGruv surfaces and semantic colors.
The normal header identifies Settings, explains that changes save automatically,
and offers Close. Compact windows retain the native title-bar close control.
General, Downloads, Rules and Tools stay in a recessed tab track. A content card
separates controls from navigation; Previous / Page N / Next remains anchored
below it. Visible labels use Proper Case without uppercasing whole headings.

The default size remains 600×640, with a 480×420 minimum capped by the existing
native monitor-work-area logic. The page planner reserves actual frame margins,
footer and rendered navigation/progress space before packing controls. Related
groups share pages when they fit; headings are charged once per group and repeated
when that group continues on another page. Compact padding serves smaller work areas.

All 45 active preferences and existing actions remain. The schema and retained
legacy value are unchanged. Six rule lists retain their independent page positions,
drafts, sorted-add behavior and deletion clamping. Stable control identities keep
focus through resizing, conditional rows and tool-progress changes. Both tool
operations retain progress and their own Cancel action.

Short option groups use compact segmented choices when their measured labels fit,
otherwise the existing stacked choices. Longer choices and section menus use
bounded option pages. Opening or paging a menu does not change a setting; selecting
an option does. The current value stays visible, and keyboard navigation remains
available. Settings and its choice menus contain no scrolling containers; native
file dialogs and ordinary text-field caret panning keep their existing behavior.

The main window, manual batch queue, tool provisioning, persistence schema and
native geometry cache are outside this styling change. No dependencies or
background services are added.

Verification combines the existing 3,009 required actual-egui Settings cases with
45-field serialization, independent list state, focus and cancellation checks;
new coverage inspects card/control bounds and bounded option paging. The full
locked Rust suite, clippy/check/MSRV and release build remain gates. An owned
private-profile native check and actual Settings image precede delivery; physical
monitor transitions and spoken accessibility are separately qualified and are not
implied by headless rendering.
