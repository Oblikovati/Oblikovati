// SPDX-License-Identifier: GPL-2.0-only
//! Direct macOS `ApplicationServices` (`AXUIElement`) native accessibility tree probe (#4301).
//!
//! Compiles a tiny Objective-C helper once per test process so macOS CI queries widget trees via
//! direct Mach `AXUIElementCopyAttributeValue` (~2 ms) instead of `System Events` AppleEvents IPC.

#[cfg(any(target_os = "macos", test))]
pub const MACOS_NATIVE_AX_OBJC_SOURCE: &str = r#"
#import <ApplicationServices/ApplicationServices.h>
#import <Foundation/Foundation.h>
#include <math.h>
#include <stdlib.h>

static id copy_ax_attr(AXUIElementRef el, CFStringRef attr) {
    CFTypeRef val = NULL;
    if (AXUIElementCopyAttributeValue(el, attr, &val) == kAXErrorSuccess && val != NULL) {
        return CFBridgingRelease(val);
    }
    return nil;
}

static NSString *copy_ax_string(AXUIElementRef el, CFStringRef attr) {
    id obj = copy_ax_attr(el, attr);
    return [obj isKindOfClass:[NSString class]] ? (NSString *)obj : @"";
}

static id copy_ax_bounds(AXUIElementRef el) {
    CFTypeRef pos_ref = NULL;
    CFTypeRef size_ref = NULL;
    id result = [NSNull null];
    if (AXUIElementCopyAttributeValue(el, kAXPositionAttribute, &pos_ref) == kAXErrorSuccess &&
        AXUIElementCopyAttributeValue(el, kAXSizeAttribute, &size_ref) == kAXErrorSuccess &&
        pos_ref != NULL && size_ref != NULL) {
        CGPoint pt = CGPointZero;
        CGSize sz = CGSizeZero;
        if (AXValueGetValue((AXValueRef)pos_ref, kAXValueCGPointType, &pt) &&
            AXValueGetValue((AXValueRef)size_ref, kAXValueCGSizeType, &sz) &&
            sz.width > 0.0 && sz.height > 0.0) {
            result = @[
                @((int)llround(pt.x)),
                @((int)llround(pt.y)),
                @((int)llround(sz.width)),
                @((int)llround(sz.height))
            ];
        }
    }
    if (pos_ref != NULL) CFRelease(pos_ref);
    if (size_ref != NULL) CFRelease(size_ref);
    return result;
}

static NSString *copy_ax_role(AXUIElementRef el) {
    NSString *role = copy_ax_string(el, kAXRoleAttribute);
    NSString *sub = copy_ax_string(el, kAXSubroleAttribute);
    if ([sub isEqualToString:@"AXDialog"] || [sub isEqualToString:@"AXApplicationStatus"] ||
        [sub isEqualToString:@"AXOutlineRow"] || [sub isEqualToString:@"AXTabButton"]) {
        return sub;
    }
    return role;
}

static NSString *copy_ax_name(AXUIElementRef el, NSString *role) {
    NSString *name = copy_ax_string(el, kAXTitleAttribute);
    if (name.length == 0) name = copy_ax_string(el, kAXDescriptionAttribute);
    if (name.length == 0 && ([role isEqualToString:@"AXStaticText"] || [role isEqualToString:@"AXApplicationStatus"])) {
        name = copy_ax_string(el, kAXValueAttribute);
    }
    return name;
}

// AccessKit gives a tab the subrole AXTabButton and puts its state in the value (#4430).
static BOOL copy_ax_checked(AXUIElementRef el, NSString *role) {
    if ([role isEqualToString:@"AXCheckBox"] || [role isEqualToString:@"AXRadioButton"] ||
        [role isEqualToString:@"AXTabButton"]) {
        id val = copy_ax_attr(el, kAXValueAttribute);
        if ([val isKindOfClass:[NSNumber class]] && [val integerValue] == 1) return YES;
        if ([val isKindOfClass:[NSString class]] && [(NSString *)val isEqualToString:@"1"]) return YES;
    }
    id sel = copy_ax_attr(el, kAXSelectedAttribute);
    return [sel respondsToSelector:@selector(boolValue)] ? [sel boolValue] : NO;
}

static BOOL copy_ax_focused(AXUIElementRef el) {
    id focused = copy_ax_attr(el, kAXFocusedAttribute);
    return [focused respondsToSelector:@selector(boolValue)] ? [focused boolValue] : NO;
}

static void walk_ax(AXUIElementRef el, int depth, NSMutableArray *out) {
    if (el == NULL || depth > 12) return;
    NSString *role = copy_ax_role(el);
    NSString *name = copy_ax_name(el, role);
    id en_obj = copy_ax_attr(el, kAXEnabledAttribute);
    BOOL enabled = [en_obj respondsToSelector:@selector(boolValue)] ? [en_obj boolValue] : YES;
    [out addObject:@{
        @"name": name ?: @"",
        @"role": role ?: @"",
        @"bounds": copy_ax_bounds(el),
        @"enabled": @(enabled),
        @"checked": @(copy_ax_checked(el, role)),
        @"focused": @(copy_ax_focused(el)),
        @"value": copy_ax_string(el, kAXValueAttribute) ?: @""
    }];
    id kids = copy_ax_attr(el, kAXChildrenAttribute);
    if (![kids isKindOfClass:[NSArray class]]) return;
    for (id child in (NSArray *)kids) {
        walk_ax((__bridge AXUIElementRef)child, depth + 1, out);
    }
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc < 2) return 2;
        pid_t pid = (pid_t)atoi(argv[1]);
        AXUIElementRef app = AXUIElementCreateApplication(pid);
        NSMutableArray *out = [NSMutableArray array];
        if (app != NULL) {
            id wins = copy_ax_attr(app, kAXWindowsAttribute);
            if ([wins isKindOfClass:[NSArray class]]) {
                for (id win in (NSArray *)wins) {
                    walk_ax((__bridge AXUIElementRef)win, 0, out);
                }
            }
            CFRelease(app);
        }
        NSData *json = [NSJSONSerialization dataWithJSONObject:out options:0 error:nil];
        if (json != nil) fwrite(json.bytes, 1, json.length, stdout);
        else fputs("[]", stdout);
    }
    return 0;
}
"#;

#[cfg(target_os = "macos")]
pub fn cached_macos_ax_probe_binary() -> Option<&'static std::path::Path> {
    static BIN: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    BIN.get_or_init(compile_macos_ax_probe).as_deref()
}

#[cfg(target_os = "macos")]
fn compile_macos_ax_probe() -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let src = dir.join(format!("obk-ax-probe-{pid}.m"));
    let bin = dir.join(format!("obk-ax-probe-{pid}"));
    std::fs::write(&src, MACOS_NATIVE_AX_OBJC_SOURCE).ok()?;
    let status = std::process::Command::new("/usr/bin/cc")
        .args([
            "-O2",
            "-framework",
            "ApplicationServices",
            "-framework",
            "Foundation",
        ])
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .status()
        .ok()?;
    let _ = std::fs::remove_file(&src);
    status.success().then_some(bin)
}
