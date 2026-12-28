// SPDX-License-Identifier: GPL-2.0-only
#include "imgui.h"
#include "imgui_internal.h"
#include "widget_dock_widths.h"
#include <cstdint>

namespace {
ImGuiID workspace_dockspace_id() {
    // Keep the original host ID so saved inner layouts survive reparenting (#4071).
    return ImHashStr("##workspace-dockspace", 0, ImHashStr("##workspace-docking-host"));
}

// A window that ImGui knows, from this session or from the saved layout, keeps its place.
bool window_has_place(const char* title) {
    return ImGui::FindWindowByName(title) || ImGui::FindWindowSettings(ImHashStr(title));
}

// The dock keeps the size one time; then the person can drag its splitter.
void resize_dock(ImGuiDockNode* dock, ImGuiAxis axis, float size) {
    if (size <= 0.0f || !dock->ParentNode) return;
    const float most = dock->ParentNode->Size[axis] * (axis == ImGuiAxis_Y ? 0.35f : 0.45f);
    dock->Size[axis] = dock->SizeRef[axis] = ImMin(size, most);
    dock->WantLockSizeOnce = true;
}

// Mirrors DockNodeCalcDropRectsAndTestMousePos in vendored Dear ImGui 1.89.2-docking (#4071).
static_assert(IMGUI_VERSION_NUM == 18920,
              "Review outer dock target geometry for the new ImGui version (#4071)");

bool is_outer_dock_target(const ImGuiWindow* outer, const ImVec2 mouse) {
    const ImVec2 size = outer->Size;
    const float half = ImMin(ImGui::GetFontSize() * 1.5f,
                             ImMax(ImGui::GetFontSize() * 0.5f, ImMin(size.x, size.y) / 8.0f));
    const float wide = ImFloor(half * 1.5f);
    const float narrow = ImFloor(half * 0.8f);
    const ImVec2 center(ImFloor(outer->Pos.x + size.x * 0.5f),
                        ImFloor(outer->Pos.y + size.y * 0.5f));
    const bool top_or_bottom = ImFabs(mouse.x - center.x) <= wide &&
        (ImFabs(mouse.y - outer->Pos.y - narrow) <= narrow ||
         ImFabs(mouse.y - outer->Pos.y - size.y + narrow) <= narrow);
    const bool left_or_right = ImFabs(mouse.y - center.y) <= wide &&
        (ImFabs(mouse.x - outer->Pos.x - narrow) <= narrow ||
         ImFabs(mouse.x - outer->Pos.x - size.x + narrow) <= narrow);
    return top_or_bottom || left_or_right;
}

ImGuiID pick_adjacent_tab(const ImGuiTabBar* bar, int removed_index, ImGuiID closing_id) {
    if (!bar || bar->Tabs.Size == 0) return 0;
    const int preferred = removed_index > 0 ? removed_index - 1 : 0;
    const int clamped = ImClamp(preferred, 0, bar->Tabs.Size - 1);
    for (int offset = 0; offset < bar->Tabs.Size; ++offset) {
        const int left = clamped - offset;
        if (left >= 0) {
            const ImGuiTabItem& tab = bar->Tabs[left];
            if (tab.ID != 0 && tab.ID != closing_id && tab.Window && tab.Window->Active)
                return tab.ID;
        }
        const int right = clamped + offset;
        if (offset > 0 && right < bar->Tabs.Size) {
            const ImGuiTabItem& tab = bar->Tabs[right];
            if (tab.ID != 0 && tab.ID != closing_id && tab.Window && tab.Window->Active)
                return tab.ID;
        }
    }
    const ImGuiTabItem& fallback = bar->Tabs[clamped];
    return fallback.ID != closing_id ? fallback.ID : 0;
}
}  // namespace

extern "C" {
std::uint32_t oblikovati_gui_workspace_dockspace(float width, float height) {
    const ImGuiID id = workspace_dockspace_id();
    ImGuiContext* context = ImGui::GetCurrentContext();
    ImGuiWindow* outer = ImGui::FindWindowByName("##workspace-outer-host");
    const bool route_outer =
        context->MovingWindow && outer && is_outer_dock_target(outer, context->IO.MousePos);
    ImGuiWindowClass blocked;
    blocked.ClassId = ImHashStr("##outer-dock-target-only");
    blocked.DockingAllowUnclassed = false;
    // The central node is the live viewport and must remain open for rendering and picks (#4069).
    return ImGui::DockSpace(
        id, ImVec2(width, height),
        ImGuiDockNodeFlags_PassthruCentralNode | ImGuiDockNodeFlags_NoDockingInCentralNode,
        route_outer ? &blocked : nullptr);
}

void oblikovati_gui_prepare_dock_hit_test(float x, float y) {
    ImGuiContext* context = ImGui::GetCurrentContext();
    const ImGuiID id = workspace_dockspace_id();
    ImGuiDockNode* node = ImGui::DockBuilderGetNode(id);
    ImGuiWindow* outer = ImGui::FindWindowByName("##workspace-outer-host");
    if (!node || !node->HostWindow || !node->HostWindow->ParentWindow || !outer) return;
    const bool route_outer = context->MovingWindow && is_outer_dock_target(outer, ImVec2(x, y));
    ImGuiWindow* inner = node->HostWindow;
    ImGuiWindow* parent = inner->ParentWindow;
    if (route_outer) {
        inner->Flags |= ImGuiWindowFlags_NoMouseInputs;
        parent->Flags |= ImGuiWindowFlags_NoMouseInputs;
    } else {
        inner->Flags &= ~ImGuiWindowFlags_NoMouseInputs;
        parent->Flags &= ~ImGuiWindowFlags_NoMouseInputs;
    }
}

std::uint32_t oblikovati_gui_outer_dockspace(float width, float height, bool seed_asset_dock,
                                             std::uint32_t* anchor) {
    const ImGuiID id = ImGui::GetID("##outer-dockspace");
    if (!ImGui::DockBuilderGetNode(id)) {
        ImGui::DockBuilderAddNode(id, ImGuiDockNodeFlags_DockSpace);
        ImGui::DockBuilderSetNodeSize(id, ImVec2(width, height));
        ImGuiID center = id;
        const float assets = seed_asset_dock ? ImMin(260.0f, width * 0.225f) : 0.0f;
        const float model = ImMin(ImClamp(width * 0.25f, 260.0f, 480.0f), width * 0.45f - assets);
        const ImGuiID left =
            ImGui::DockBuilderSplitNode(center, ImGuiDir_Left, model / width, nullptr, &center);
        ImGui::DockBuilderDockWindow("Model", left);
        ImGui::DockBuilderDockWindow("Log", left);
        ImGui::DockBuilderDockWindow("Favorites", left);
        if (seed_asset_dock) {
            const ImGuiID right = ImGui::DockBuilderSplitNode(
                center, ImGuiDir_Right,
                assets / ImMax(1.0f, width - model - outer_splitter_width), nullptr, &center);
            ImGui::DockBuilderDockWindow("Material Browser", right);
            ImGui::DockBuilderDockWindow("Appearance Browser", right);
        }
        ImGui::DockBuilderFinish(id);
    }
    return draw_outer_dockspace(id, ImVec2(width, height), *anchor);
}

// The first placement of an add-in window (#4411). A saved or existing window keeps its place.
// Sides: 1 left, 2 right, 3 bottom. The result is false until the outer dockspace exists.
// A layout of an add-in moves the window `again` and gives the dock its size (#4423).
bool oblikovati_gui_dock_window_at(const char* title, int side, float size, bool again) {
    if (!again && window_has_place(title)) return true;
    const ImGuiWindow* outer = ImGui::FindWindowByName("##workspace-outer-host");
    if (!outer) return false;
    const ImGuiID root = ImHashStr("##outer-dockspace", 0, outer->ID);
    ImGuiDockNode* center = ImGui::DockBuilderGetCentralNode(root);
    if (!center) return false;
    const ImGuiAxis axis = side == 3 ? ImGuiAxis_Y : ImGuiAxis_X;
    const int child = side == 1 ? 0 : 1;
    for (ImGuiDockNode* node = center; node->ParentNode; node = node->ParentNode) {
        ImGuiDockNode* there = node->ParentNode->ChildNodes[child];
        if (node->ParentNode->SplitAxis != axis || there == node || !there) continue;
        if (again) resize_dock(there, axis, size);
        while (there->ChildNodes[0]) there = there->ChildNodes[0];
        ImGui::DockBuilderDockWindow(title, there->ID);
        return true;
    }
    const ImGuiDir direction =
        side == 1 ? ImGuiDir_Left : side == 2 ? ImGuiDir_Right : ImGuiDir_Down;
    const float extent = ImMax(1.0f, center->Size[axis]);
    ImGuiID rest = center->ID;
    const ImGuiID dock = ImGui::DockBuilderSplitNode(
        center->ID, direction, ImClamp(size / extent, 0.1f, 0.45f), nullptr, &rest);
    ImGui::DockBuilderDockWindow(title, dock);
    ImGui::DockBuilderFinish(root);
    return true;
}

bool oblikovati_gui_dock_window_beside(const char* title, const char* group) {
    if (window_has_place(title)) return true;
    const ImGuiWindow* group_window = ImGui::FindWindowByName(group);
    if (!group_window || !group_window->DockNode) return false;
    ImGui::DockBuilderDockWindow(title, group_window->DockNode->ID);
    return true;
}

// The seeded place of a panel that never opened is the first dock at the left. When the user moved
// the browser away from there, the panel opened in a dock of its own (#4404). A place that the
// user gave to the panel stays.
void oblikovati_gui_follow_tab_group(const char* title, const char* group) {
    const ImGuiWindow* leader = ImGui::FindWindowByName(group);
    if (!leader || !leader->DockNode) return;
    if (const ImGuiWindow* existing = ImGui::FindWindowByName(title)) {
        if (existing->Active) return;
        const ImGuiDockNode* previous =
            existing->DockId != 0 ? ImGui::DockBuilderGetNode(existing->DockId) : nullptr;
        if (previous && previous->Windows.Size > 0) return;
        ImGui::DockBuilderDockWindow(title, leader->DockNode->ID);
        return;
    }
    const ImGuiWindowSettings* saved = ImGui::FindWindowSettings(ImHashStr(title));
    if (!saved || saved->DockId == 0) return;
    const ImGuiDockNode* seeded = ImGui::DockBuilderGetNode(saved->DockId);
    if (seeded && seeded->Windows.Size > 0) return;
    ImGui::DockBuilderDockWindow(title, leader->DockNode->ID);
}

void oblikovati_gui_ensure_tabbed_window(const char* title, const char* group) {
    oblikovati_gui_dock_window_beside(title, group);
}

std::uint32_t oblikovati_gui_exchange_model_dock_tab(std::uint32_t selected) {
    ImGuiWindow* model = ImGui::FindWindowByName("Model");
    const int last_frame = GImGui ? GImGui->FrameCount : 0;
    const bool model_open =
        model && model->DockNode && (model->Active || model->LastFrameActive >= last_frame);
    if (!model_open) return 0;
    ImGuiDockNode* node = model->DockNode;
    ImGuiTabBar* tabs = node->TabBar;
    if (!tabs) return model->TabId;

    const ImGuiID outgoing = tabs->NextSelectedTabId != 0
        ? tabs->NextSelectedTabId
        : (tabs->SelectedTabId != 0 ? tabs->SelectedTabId : tabs->VisibleTabId);
    if (!selected || selected == outgoing) return outgoing;
    const ImGuiTabItem* target = ImGui::TabBarFindTabByID(tabs, selected);
    const bool target_open = target && target->Window && target->Window->DockNode == node &&
        (target->Window->Active || target->Window->LastFrameActive >= last_frame);
    if (!target_open) selected = model->TabId;
    if (selected != outgoing) {
        node->SelectedTabId = selected;
        tabs->SelectedTabId = selected;
        tabs->NextSelectedTabId = selected;
        if (target_open && target && target->Window) {
            ImGui::FocusWindow(target->Window);
        } else {
            ImGui::FocusWindow(model);
        }
    }
    return outgoing;
}

bool oblikovati_gui_outer_bottom_span(std::uint32_t id, float* left, float* right) {
    ImGuiDockNode* root = ImGui::DockBuilderGetNode(id);
    ImGuiDockNode* node = ImGui::DockBuilderGetCentralNode(id);
    if (!root || !node) return false;
    ImGuiDockNode* bottom = nullptr;
    while (node->ParentNode) {
        ImGuiDockNode* parent = node->ParentNode;
        if (parent->SplitAxis == ImGuiAxis_Y && parent->ChildNodes[0] == node &&
            parent->ChildNodes[1])
            bottom = parent->ChildNodes[1];
        node = parent;
    }
    if (!bottom || !bottom->IsVisible || bottom->Size.x <= 0) return false;
    *left = bottom->Pos.x;
    *right = bottom->Pos.x + bottom->Size.x;
    return true;
}

bool oblikovati_gui_dockspace_center(std::uint32_t id, float* left, float* top, float* right,
                                     float* bottom) {
    const ImGuiDockNode* center = ImGui::DockBuilderGetCentralNode(id);
    if (!center || center->Size.x <= 0 || center->Size.y <= 0) return false;
    *left = center->Pos.x;
    *top = center->Pos.y;
    *right = center->Pos.x + center->Size.x;
    *bottom = center->Pos.y + center->Size.y;
    return true;
}

bool oblikovati_gui_window_is_docked() { return ImGui::IsWindowDocked(); }

void oblikovati_gui_close_dock_tab(const char* title) {
    ImGuiWindow* window = ImGui::FindWindowByName(title);
    if (!window || !window->DockIsActive || !window->DockNode) return;

    ImGuiTabBar* bar = window->DockNode->TabBar;
    if (bar && (bar->Flags & ImGuiTabBarFlags_DockNode)) {
        const ImGuiID closing_id = window->TabId;
        int closing_idx = -1;
        for (int i = 0; i < bar->Tabs.Size; ++i) {
            if (bar->Tabs[i].ID == closing_id) {
                closing_idx = i;
                break;
            }
        }
        const bool was_selected = bar->SelectedTabId == closing_id ||
                                  bar->NextSelectedTabId == closing_id ||
                                  window->DockNode->SelectedTabId == closing_id;
        ImGui::TabBarRemoveTab(bar, closing_id);
        if (was_selected) {
            const ImGuiID restored = pick_adjacent_tab(bar, closing_idx, closing_id);
            if (restored != 0) {
                bar->SelectedTabId = restored;
                bar->NextSelectedTabId = restored;
                window->DockNode->SelectedTabId = restored;
            }
        }
    }
    window->DockTabWantClose = true;
}

bool oblikovati_gui_window_has_dock(const unsigned char* title) {
    const char* name = reinterpret_cast<const char*>(title);
    const ImGuiWindow* window = ImGui::FindWindowByName(name);
    const auto* saved = window ? nullptr : ImGui::FindWindowSettings(ImHashStr(name));
    const ImGuiID dock = window ? window->DockId : saved ? saved->DockId : 0;
    return dock != 0 && ImGui::DockBuilderGetNode(dock) != nullptr;
}

bool oblikovati_gui_dock_tab_is_selected(const char* title) {
    const ImGuiWindow* window = ImGui::FindWindowByName(title);
    if (!window || !window->DockNode) return false;
    const ImGuiTabBar* bar = window->DockNode->TabBar;
    if (bar) {
        return bar->SelectedTabId == window->TabId || bar->VisibleTabId == window->TabId;
    }
    return window->DockNode->SelectedTabId == window->TabId;
}

// The place of the tab of a panel, or of its title bar while the panel floats alone.
bool oblikovati_gui_panel_tab(const char* title, float bounds[4]) {
    const ImGuiWindow* window = ImGui::FindWindowByName(title);
    if (!window || !window->Active) return false;
    const bool docked = window->DockIsActive;
    if (docked && (!window->DockNode || window->DockNode->IsHiddenTabBar())) return false;
    const ImRect tab = docked ? window->DockTabItemRect : window->TitleBarRect();
    bounds[0] = tab.Min.x;
    bounds[1] = tab.Min.y;
    bounds[2] = tab.Max.x;
    bounds[3] = tab.Max.y;
    return tab.GetWidth() > 0.0f && tab.GetHeight() > 0.0f;
}

std::uint32_t oblikovati_gui_dock_selected_tab_id(const char* title) {
    ImGuiWindow* window = ImGui::FindWindowByName(title);
    if (!window || !window->DockNode) return 0;
    ImGuiTabBar* bar = window->DockNode->TabBar;
    const ImGuiID tab_id = (bar && bar->SelectedTabId != 0) ? bar->SelectedTabId
                                                            : window->DockNode->SelectedTabId;
    if (bar && tab_id != 0) {
        if (const ImGuiTabItem* tab = ImGui::TabBarFindTabByID(bar, tab_id)) {
            if (tab->Window) return tab->Window->ID;
        }
    }
    return tab_id;
}

void oblikovati_gui_select_dock_tab(const char* title) {
    ImGuiWindow* window = ImGui::FindWindowByName(title);
    if (!window || !window->DockNode) return;
    window->DockNode->SelectedTabId = window->TabId;
    if (ImGuiTabBar* bar = window->DockNode->TabBar) {
        bar->SelectedTabId = window->TabId;
        bar->NextSelectedTabId = window->TabId;
    }
}
}
