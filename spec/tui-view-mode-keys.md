# Person Detail View Mode Keybindings (`spec/tui-view-mode-keys.md`)

- `Up / Down (j / k)`: Move focus between fields and list items.
- `PageUp / PageDown`: Move focus up/down {page_size} items (clamped to first/last item).
- `Home / End`: Jump focus to the first / last item.
- `Tab / Shift+Tab`: Jump between sections (Metadata → TODOs → Events).
- `Enter / e`: Enter Edit Mode for the currently focused field, Todo, or Event.
- `Ctrl+A`: Add a new item to the currently focused list section (todo or events) and immediately enter Edit Mode for it.
- `d`: Delete the currently focused Todo or Event item from the draft (with y/n confirmation).
- `x`: Complete TODO quick action (when focused on a Todo item): moves the focused Todo item into person.events keeping its date, how, and text (opening Edit Mode on the new event so the user can refine the note), removes the item from person.todo, and updates the draft when leaving Edit Mode.
- `p`: Open the Postpone TODO popup for the focused Todo item, shifting its date to max(today, todo.date) + N days, re-sorting, and saving immediately.
- `Ctrl+S`: Validate and save changes to the .yaml file, then return to TodoListView (stays on PersonDetailView with an error popup if validation/saving fails).
- `Esc / <`: If there are unsaved changes, opens an Unsaved Person confirmation popup (Save before closing (s), Keep editing (Esc), Forget about it (f)); if unchanged, returns immediately to TodoListView.
- `h`: Show / close this help window.
