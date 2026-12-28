#!/usr/bin/python3
"""Waits for the button of Hyper PDF with the given name and presses it.

A text field with that name gets the keyboard focus instead.
"""
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

FIELD = Atspi.Role.ENTRY
ROLES = (Atspi.Role.PUSH_BUTTON, Atspi.Role.TOGGLE_BUTTON, FIELD)


def controls(element):
    """Everything below the element that can be used now, in reading order."""
    try:
        if element.get_role() in ROLES and element.get_state_set().contains(Atspi.StateType.ENABLED):
            yield element.get_name() or "", element
        children = [element.get_child_at_index(i) for i in range(element.get_child_count())]
    except GLib.Error:
        return  # It disappeared while the page was changing.
    for child in children:
        if child:
            yield from controls(child)


def use(element):
    if element.get_role() == FIELD:
        return element.get_component_iface().grab_focus()
    return element.get_action_iface().do_action(0)


def main(wanted):
    desktop = Atspi.get_desktop(0)
    # Without this, later tries would see the page as it was at the first one.
    desktop.set_cache_mask(Atspi.Cache.NONE)
    names = []
    for _ in range(60):
        found = list(controls(desktop))
        names = [name for name, _ in found]
        exact = [pair for pair in found if pair[0] == wanted]
        for name, element in (exact or [pair for pair in found if wanted in pair[0]])[:1]:
            try:
                if use(element):
                    print(f"Pressed {name}")
                    return
            except GLib.Error as error:
                print(f"Trying {name} again: {error.message}")
        time.sleep(1)
    sys.exit(f"No button {wanted} among: {' / '.join(names)}")


main(sys.argv[1])
