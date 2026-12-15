const std = @import("std");

// Mirrors include/gaf_plugin.h from give-af-core.
const Plugin = extern struct {
    name: [*:0]const u8,
    on_flow_open: ?*const fn (self: *Plugin) callconv(.c) ?*anyopaque,
    on_flow_close: ?*const fn (self: *Plugin, flow_ctx: ?*anyopaque) callconv(.c) void,
    on_packet: *const fn (
        self: *Plugin,
        flow_ctx: ?*anyopaque,
        state: u32,
        packet_id: u32,
        direction: u8,
        data: [*]const u8,
        len: usize,
    ) callconv(.c) u32,
};

const GAF_PASS: u32 = 0;
const GAF_DROP: u32 = 1;

/// Per-flow state tracked by this library.
const Flow = struct { count: u32 };

/// Drop a flow after this many packets (example stateful rule).
const max_packets_per_flow: u32 = 10000;

fn flowOpen(self: *Plugin) callconv(.c) ?*anyopaque {
    _ = self;
    const f = std.heap.page_allocator.create(Flow) catch return null;
    f.* = .{ .count = 0 };
    return f;
}

fn flowClose(self: *Plugin, flow_ctx: ?*anyopaque) callconv(.c) void {
    _ = self;
    if (flow_ctx) |c| {
        const f: *Flow = @ptrCast(@alignCast(c));
        std.heap.page_allocator.destroy(f);
    }
}

fn onPacket(
    self: *Plugin,
    flow_ctx: ?*anyopaque,
    state: u32,
    packet_id: u32,
    direction: u8,
    data: [*]const u8,
    len: usize,
) callconv(.c) u32 {
    _ = self;
    _ = state;
    _ = packet_id;
    _ = direction;
    _ = data;
    _ = len;
    if (flow_ctx) |c| {
        const f: *Flow = @ptrCast(@alignCast(c));
        f.count += 1;
        if (f.count > max_packets_per_flow) return GAF_DROP;
    }
    return GAF_PASS;
}

const plugin = Plugin{
    .name = "pktcount",
    .on_flow_open = &flowOpen,
    .on_flow_close = &flowClose,
    .on_packet = &onPacket,
};

export fn gaf_plugin_init() *Plugin {
    return @constCast(&plugin);
}

test "flow passes until cap, then drops" {
    const p = gaf_plugin_init();
    const flow = p.on_flow_open.?(p).?;
    defer p.on_flow_close.?(p, flow);
    var data: [4]u8 = .{ 0, 0, 0, 0 };
    for (0..max_packets_per_flow) |_| {
        try std.testing.expectEqual(GAF_PASS, p.on_packet(p, flow, 0, 0, 0, &data, data.len));
    }
    try std.testing.expectEqual(GAF_DROP, p.on_packet(p, flow, 0, 0, 0, &data, data.len));
}

test "null flow context always passes" {
    const p = gaf_plugin_init();
    var data: [4]u8 = .{ 0, 0, 0, 0 };
    for (0..max_packets_per_flow + 5) |_| {
        try std.testing.expectEqual(GAF_PASS, p.on_packet(p, null, 0, 0, 0, &data, data.len));
    }
}
