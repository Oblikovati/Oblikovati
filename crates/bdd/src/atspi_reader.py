# SPDX-License-Identifier: GPL-2.0-only
"""Read the widgets of an application through AT-SPI, one JSON line for each process number.

The process stays between two reads, and it asks for all widgets of a level at the same time.
A new process with one question after the other took four times longer (#4429).
"""

import json
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib

REGISTRY = ("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root")
DBUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus")
ACCESSIBLE = "org.a11y.atspi.Accessible"
PROPERTIES = "org.freedesktop.DBus.Properties"
DEEPEST_LEVEL = 12
ANSWER_LIMIT_MS = 10_000
STATE = Atspi.StateType
# A button that stays down, for example the header of an open section, is PRESSED.
CHOSEN = (STATE.CHECKED, STATE.SELECTED, STATE.PRESSED)


class Bus:
    """The accessibility bus with questions that do not wait for each other."""

    def __init__(self):
        session = Gio.bus_get_sync(Gio.BusType.SESSION, None)
        place = ("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")
        address = session.call_sync(*place, None, None, 0, -1, None).unpack()[0]
        flags = (
            Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
            | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        )
        self.connection = Gio.DBusConnection.new_for_address_sync(
            address, flags, None, None
        )
        self.waiting = 0

    def ask(self, target, interface, method, arguments, keep):
        """Give the answer to `keep`; a widget without this method gives None."""

        def answered(connection, result):
            self.waiting -= 1
            try:
                keep(connection.call_finish(result).unpack())
            except GLib.Error:
                keep(None)

        self.waiting += 1
        call = (*target, interface, method, arguments, None, 0, ANSWER_LIMIT_MS, None)
        self.connection.call(*call, answered)

    def ask_now(self, target, interface, method, arguments=None):
        answers = []
        self.ask(target, interface, method, arguments, answers.append)
        self.finish()
        return answers[0]

    def finish(self):
        context = GLib.MainContext.default()
        while self.waiting:
            context.iteration(True)


class Widget:
    """One widget and the answers about it."""

    def __init__(self, target):
        self.target = tuple(target)
        self.answers = {}
        self.children = []

    def ask(self, bus):
        questions = {
            "children": (ACCESSIBLE, "GetChildren", None),
            "state": (ACCESSIBLE, "GetState", None),
            "role": (ACCESSIBLE, "GetRole", None),
            "texts": (PROPERTIES, "GetAll", GLib.Variant("(s)", (ACCESSIBLE,))),
            "place": (
                "org.a11y.atspi.Component",
                "GetExtents",
                GLib.Variant("(u)", (int(Atspi.CoordType.SCREEN),)),
            ),
            "content": (
                "org.a11y.atspi.Text",
                "GetText",
                GLib.Variant("(ii)", (0, -1)),
            ),
        }
        for name, question in questions.items():
            keep = lambda answer, name=name: self.answers.__setitem__(name, answer)
            bus.ask(self.target, *question, keep)

    def answer(self, name, default):
        found = self.answers.get(name)
        return default if found is None else found[0]

    def add_children(self):
        self.children = [Widget(child) for child in self.answer("children", [])]
        return self.children

    def description(self):
        words = self.answer("state", None)
        words = [1 << int(STATE.ENABLED), 0] if words is None else words
        has = lambda state: bool(words[int(state) // 32] >> (int(state) % 32) & 1)
        texts = self.answer("texts", {})
        role = Atspi.role_get_name(Atspi.Role(self.answer("role", 0))) or ""
        has_content = role != "label" and self.answers.get("content") is not None
        value = self.answer("content", "") if has_content else texts.get("Description")
        x, y, width, height = self.answer("place", (0, 0, 0, 0))
        return {
            "name": texts.get("Name", ""),
            "role": role,
            "bounds": [x, y, width, height] if width > 0 and height > 0 else None,
            "enabled": has(STATE.ENABLED),
            "checked": any(has(state) for state in CHOSEN),
            "focused": has(STATE.FOCUSED),
            "value": value or "",
            "modal": has(STATE.MODAL),
        }

    def in_tree_order(self):
        yield self.description()
        for child in self.children:
            yield from child.in_tree_order()


def applications(bus, process):
    """The registered applications of `process`; there is none before its first window."""
    children = bus.ask_now(REGISTRY, ACCESSIBLE, "GetChildren") or ([],)
    for name, path in children[0]:
        question = ("GetConnectionUnixProcessID", GLib.Variant("(s)", (name,)))
        if bus.ask_now(DBUS, DBUS[0], *question) == (process,):
            yield Widget((name, path))


def read(bus, process):
    roots = list(applications(bus, process))
    level = roots
    for _ in range(DEEPEST_LEVEL + 1):
        for widget in level:
            widget.ask(bus)
        bus.finish()
        level = [child for widget in level for child in widget.add_children()]
        if not level:
            break
    return [entry for root in roots for entry in root.in_tree_order()]


def main():
    bus = Bus()
    for line in sys.stdin:
        print(json.dumps(read(bus, int(line))), flush=True)


main()
