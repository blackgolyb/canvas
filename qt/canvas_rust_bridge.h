#pragma once

#include <cstdint>

struct CanvasQtVulkanDeviceInfo
{
    std::uint64_t physical_device = 0;
    std::uint64_t device = 0;
    std::uint32_t queue_family_index = 0;
    std::uint32_t queue_index = 0;
};

struct CanvasQtViewportTextureInfo
{
    std::uint64_t image = 0;
    std::int32_t layout = 0;
    std::uint32_t width = 0;
    std::uint32_t height = 0;
    std::int32_t generation = 0;
};

extern "C" bool canvas_qt_init_gpu();
extern "C" bool canvas_qt_vulkan_device_info(CanvasQtVulkanDeviceInfo *out);
extern "C" bool canvas_qt_viewport_texture_info(std::int32_t generation, CanvasQtViewportTextureInfo *out);
