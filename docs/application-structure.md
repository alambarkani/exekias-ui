# Application structure

Run `cargo run -p exekias-gallery --example dashboard` for a working [project dashboard](../gallery/examples/dashboard/main.rs). Add a task, mark it complete, filter the list, open the bell and clear completed tasks. Ctrl+K or Command+K opens the dashboard command palette. The demo uses local sample data and resets on exit.

![Athena Studio project dashboard](dashboard.png)

The [gallery](../gallery/src/showcase) includes 44 Phase 3 examples. Run `cargo run -p exekias-gallery -- "Command Palette"` to open one directly. Press Ctrl+K or Command+K in the gallery to search the page list and Enter to open the first match.

## Layout

| Component | Usage |
| --- | --- |
| Container | Constrain the inner width and apply padding. |
| Stack | Arrange children vertically or horizontally. Enable wrapping on horizontal rows. |
| Flex | Divide a row by relative weights after subtracting gaps. The closure receives the original column index. |
| Grid | Align cells by column. Use a stable ID and call `ui.end_row()`. |
| Spacer | Reserve space along the current layout axis. |
| ScrollArea | Bound overflow. For long lists with fixed row heights, use `show_rows`. |
| ResizablePanel | Put an adjustable panel on an edge before rendering central content. |
| SplitView | Bind a fraction from 0.1 to 0.9. Drag or use arrow keys. Double-click resets to equal widths. |
| Collapsible | Use a stable salt to remember disclosure state independently of title changes. |
| Accordion | Store an optional section index. At most one section stays expanded. |
| AspectRatio | Clip children to a fixed width-to-height ratio. |

Give each split pane its own ScrollArea if the contents may overflow. The panes are clipped independently. Store the fraction in your app to retain it.

```rust
use egui_exekias::prelude::*;

fn editor(ui: &mut egui::Ui, fraction: &mut f32) {
    SplitView::new(fraction).height(220.).show(
        ui,
        |ui| { ui.label("Explorer"); },
        |ui| { ui.label("Document"); },
    );
}
```

## Navigation

Tabs, NavigationBar, Sidebar and Stepper take a mutable zero-based index and a label slice. Check the returned response's `changed()` flag to handle navigation. Use the horizontal arrow keys, or Up and Down for Sidebar. Home and End jump to the first and last items.

Breadcrumbs returns the chosen ancestor. Pagination clamps its page when results shrink. TreeView accepts nested TreeNode slices with distinct, stable numeric keys. MenuBar and DropdownMenu use egui menu closures. ContextMenu takes a target response. Toolbar wraps its actions across rows.

Keep CommandPalette in application state. Call `show` every frame to process a configured shortcut. Open it with `open()`, type to filter, use Up and Down, and press Enter or Escape. Selection returns the original index in the command list. The gallery's palette preview uses Ctrl+Shift+P or Command+Shift+P.

## Feedback

Alert, Badge, StatusIndicator and Toast share Info, Success, Warning and Error severities. Supply a meaningful text label with each status. EmptyState and ErrorState support an action closure for creating content or retrying a task.

Keep NotificationCenter in application state. On an event, call `center.push(ui, Toast::new(Severity::Success, "Saved"))`. Render `center.show_toasts(ui, "workspace")` every frame with a stable salt. Up to four messages appear at once. Expired toasts remain in the most recent 100 history entries until dismissed or cleared with `center.show(ui)`.

ProgressBar and CircularProgress accept fractions. Spinner and Skeleton honor the theme's reduced-motion preference. LoadingOverlay disables the controls in its closure while preserving layout. The closure continues to execute, so keep side effects behind interaction checks.

## Overlays

Dialog, Drawer, Sheet and ConfirmationDialog share modal blocking, backdrop dismissal, Escape and focus restoration. Call them at a stable position each frame and keep open flags in app state. Wrap repeated instances in `ui.push_id` with a stable key. Approval requires an explicit action.

```rust
use egui_exekias::prelude::*;

fn approved(ui: &mut egui::Ui, open: &mut bool) -> bool {
    if ui.primary_button("Archive").clicked() {
        *open = true;
    }
    ConfirmationDialog::new("Archive project?", "Move it to the archive.")
        .action("Archive")
        .show(ui, open) == Some(true)
}
```

Use Modal for custom blocking content and handle its response yourself. FloatingPanel creates a movable, nonblocking window. Popover attaches interactive controls to a click target. Tooltip and HoverCard supply supplementary details on hover. Keep important actions available without hover.

## Native egui integrations

The prelude directly reexports egui Grid, ScrollArea, Panel as ResizablePanel, CollapsingHeader as Collapsible, MenuBar, MenuButton as DropdownMenu, ProgressBar, Modal, Tooltip and Window as FloatingPanel. These use the application's egui style. The other Phase 3 controls compose native widgets, painter output and Exekias theme tokens.
