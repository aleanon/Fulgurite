"""M54/T54.3 — the role column: what `ui.getTree` must report for each
driven widget's node (the inventory entry's own node, or its fourth
element when the selector names a part).

A drive that clicks a checkbox and reads the flag back proves the flag;
it says nothing about what a screen reader is told the control is. The
runner asserts the node's role against this table before the first
action, prints both, and `run.py --manifest-only` refuses an inventory
entry with no row here, so a new widget cannot be driven without saying
what it is. `GenericContainer` is a claim like any other: `PullToRefresh`
is a gesture wrapper around content that has its own role.
"""

ROLES = {
    # Pressable since M57/B2, and published as one since M91/R-l-14: a
    # button named by its text, with its selected state as `toggled`.
    "Chip": "Button",
    "PickList": "ComboBox",
    "Combobox": "ComboBox",
    # A menu, not a combo box, since M57/B23: it runs a command and has
    # no value.
    "Menu": "Menu",
    # M90/T90.4: a wrapper that claims a context menu (`ShowContextMenu`);
    # the button it wraps speaks, and its rows are a `Menu`.
    "ContextMenu": "GenericContainer",
    # M90/T90.5: the drawn menu bar; each title is a `MenuItem` child.
    "MenuBar": "MenuBar",
    "Pagination": "ListBox",
    "Tree": "Tree",
    "DataGrid": "Grid",
    "NumberInput": "SpinButton",
    "RangeSlider": "Slider",
    "SearchField": "TextInput",
    # M91/R-l-14: the Wrap demo is six Chips, read off the first, and a
    # Chip is a Button since then. Grid's cells are Badges, still Labels.
    "Wrap": "Button",
    "Grid": "Label",
    # M85/T85.1: a `Fixed` bar, layout rather than content, so hidden
    # from a reader (M57/D7); its role is the generic one it is built with.
    "Layout": "GenericContainer",
    "SplitPane": "Splitter",
    "Accordion": "DisclosureTriangle",
    "PaneGrid": "Group",
    "Tabs": "TabList",
    "BottomNav": "TabList",
    "NavigationRail": "TabList",
    "AppBar": "Banner",
    "PullToRefresh": "GenericContainer",
    "ColorPicker": "ComboBox",
    "DatePicker": "ComboBox",
    "TimePicker": "ComboBox",
    "FilePicker": "ComboBox",
    "RichText": "Paragraph",
    "Markdown": "Paragraph",
    # M87/T87.3: the paragraph; each link is a `Link` child of it.
    "LinkedMarkdown": "Paragraph",
    "RichTextEditor": "TextInput",
    "PaintBox": "Canvas",
    # M82/T82.8: text at an angle is still a label to a reader.
    "VectorText": "Label",
    "Select": "ComboBox",
    "ScrollView": "ScrollView",
    "Card": "Group",
    # M85/T85.2: a box that offsets its child; the child speaks.
    "Pin": "GenericContainer",
    # M85/T85.4: a box told when it enters the view; the child speaks.
    "Pop": "GenericContainer",
    "Toast": "Status",
    "Tooltip": "Group",
    "TextInput": "TextInput",
    # M81/T81.6: the same field, seeded right to left.
    "TextInput RTL": "TextInput",
    "TextArea": "MultilineTextInput",
    # A label takes no input; its demo's switch restyles it (M80/T80.2).
    "Label": "Label",
    # M80/T80.4: read-only text a reader selects; it announces as a label.
    "Selectable": "Label",
    "Slider": "Slider",
    "Button": "Button",
    "CheckBox": "CheckBox",
    "Switch": "Switch",
    "Radio": "RadioButton",
    # M84/T84.3: an animated image is an `Image` whose frame moves.
    "Image": "Image",
    # M84/T84.8: a video, which a reader can toggle and seek.
    "Video": "Video",
    "Modal": "Dialog",
    "Sheet": "Dialog",
    "Drawer": "Dialog",
}
