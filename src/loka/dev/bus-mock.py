#!/usr/bin/python3 -I
"""Fake NetworkManager and logind on a private bus, to test loka's Wi-Fi and brightness code
without touching the network or the screen.

  dbus-run-session -- loka/dev/bus-test.sh

Access points: "Mock Cafe" (WPA2, connects, two of them), "Mock Fails" (WPA3, the connection
fails) and an open "Mock Free". logind takes SetBrightness, 30 ms per call. Every call is written
as one JSON line to the file named by NM_MOCK_LOG.
"""
import time
import json
import os

import dbus
import dbus.mainloop.glib
import dbus.service
from gi.repository import GLib

NM = "org.freedesktop.NetworkManager"
PROPS = "org.freedesktop.DBus.Properties"
LOG = os.environ.get("NM_MOCK_LOG", "/dev/null")


def log(**kw):
    with open(LOG, "a") as f:
        f.write(json.dumps(kw) + "\n")


def plain(v):
    """dbus-python values to JSON-able ones (byte arrays become text)."""
    if isinstance(v, dbus.Array) and v.signature == "y":
        return bytes(v).decode()
    if isinstance(v, dict):
        return {str(k): plain(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [plain(x) for x in v]
    if isinstance(v, (dbus.String, dbus.ObjectPath)):
        return str(v)
    if isinstance(v, (dbus.UInt32, dbus.Int32, dbus.Byte)):
        return int(v)
    return v


class Obj(dbus.service.Object):
    def __init__(self, bus, path, props):
        super().__init__(bus, path)
        self.props = props   # {interface: {name: value}}

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, iface, name):
        try:
            return self.props[iface][name]
        except KeyError:
            raise dbus.exceptions.DBusException(f"no property {iface}.{name}", name="org.freedesktop.DBus.Error.UnknownProperty")

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, iface):
        return self.props.get(iface, {})


def ssid(s):
    return dbus.Array([dbus.Byte(b) for b in s.encode()], signature="y")


class AP(Obj):
    def __init__(self, bus, n, name, strength, flags, wpa, rsn):
        super().__init__(bus, f"/org/freedesktop/NetworkManager/AccessPoint/{n}", {
            f"{NM}.AccessPoint": {"Ssid": ssid(name), "Strength": dbus.Byte(strength), "Flags": dbus.UInt32(flags),
                                  "WpaFlags": dbus.UInt32(wpa), "RsnFlags": dbus.UInt32(rsn)}})


class Wireless(Obj):
    def __init__(self, bus, path, kind, aps):
        super().__init__(bus, path, {f"{NM}.Device": {"DeviceType": dbus.UInt32(kind), "State": dbus.UInt32(100)}})
        self.aps = aps

    @dbus.service.method(f"{NM}.Device.Wireless", out_signature="ao")
    def GetAllAccessPoints(self):
        return dbus.Array(self.aps, signature="o")


class Profile(Obj):
    def __init__(self, bus, n):
        self.path = f"/org/freedesktop/NetworkManager/Settings/{n}"
        super().__init__(bus, self.path, {})

    @dbus.service.method(f"{NM}.Settings.Connection")
    def Delete(self):
        log(call="Delete", path=self.path)
        self.remove_from_connection()


class Active(Obj):
    def __init__(self, bus, n, ok):
        self.path = f"/org/freedesktop/NetworkManager/ActiveConnection/{n}"
        super().__init__(bus, self.path, {f"{NM}.Connection.Active": {"State": dbus.UInt32(1)}})
        GLib.timeout_add(400, self.settle, ok)

    def settle(self, ok):
        self.props[f"{NM}.Connection.Active"]["State"] = dbus.UInt32(2 if ok else 4)
        return False


class Session(Obj):
    def __init__(self, bus):
        super().__init__(bus, "/org/freedesktop/login1/session/auto", {})

    @dbus.service.method("org.freedesktop.login1.Session", in_signature="ssu")
    def SetBrightness(self, subsystem, name, level):
        time.sleep(0.03)
        log(call="SetBrightness", subsystem=str(subsystem), level=int(level))


class Manager(Obj):
    def __init__(self, bus):
        super().__init__(bus, "/org/freedesktop/NetworkManager", {NM: {"WirelessEnabled": True}})
        self.bus, self.n = bus, 0
        self.keep = []

    @dbus.service.method(NM, out_signature="ao")
    def GetDevices(self):
        return dbus.Array(["/org/freedesktop/NetworkManager/Devices/1", "/org/freedesktop/NetworkManager/Devices/2"], signature="o")

    @dbus.service.method(NM, in_signature="a{sa{sv}}oo", out_signature="oo")
    def AddAndActivateConnection(self, settings, device, ap):
        self.n += 1
        name = plain(settings)["802-11-wireless"]["ssid"]
        log(call="AddAndActivateConnection", settings=plain(settings), device=str(device), ap=str(ap))
        p, a = Profile(self.bus, self.n), Active(self.bus, self.n, ok=name != "Mock Fails")
        self.keep += [p, a]
        return dbus.ObjectPath(p.path), dbus.ObjectPath(a.path)


def main():
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    name = dbus.service.BusName(NM, bus)
    login = dbus.service.BusName("org.freedesktop.login1", bus)
    aps = [AP(bus, 1, "Mock Cafe", 40, 1, 0, 0x188), AP(bus, 2, "Mock Cafe", 80, 1, 0, 0x188),
           AP(bus, 3, "Mock Fails", 70, 1, 0, 0x488), AP(bus, 4, "Mock Free", 60, 0, 0, 0)]
    keep = [name, login, Session(bus), Manager(bus), *aps,
            Wireless(bus, "/org/freedesktop/NetworkManager/Devices/1", 2, [a.__dbus_object_path__ for a in aps]),
            Wireless(bus, "/org/freedesktop/NetworkManager/Devices/2", 1, [])]
    print("bus-mock ready", flush=True)
    GLib.MainLoop().run()
    del keep


if __name__ == "__main__":
    main()
