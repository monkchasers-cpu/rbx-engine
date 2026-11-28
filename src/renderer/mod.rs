//! DirectX 12 renderer for maximum FPS performance

use anyhow::{Result, Context};
use std::sync::Arc;
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{
        Direct3D12::*,
        Dxgi::{self, *},
    },
    UI::WindowsAndMessaging::GetClientRect,
};
use crate::platform::WindowHandle;

pub struct Renderer {
    device: ID3D12Device,
    command_queue: ID3D12CommandQueue,
    swap_chain: IDXGISwapChain3,
    render_targets: Vec<ID3D12Resource>,
    rtv_heap: ID3D12DescriptorHeap,
    rtv_descriptor_size: u32,
    frame_index: u32,
    fence: ID3D12Fence,
    fence_value: u64,
    fence_event: windows::Win32::Foundation::HANDLE,
    command_allocators: [ID3D12CommandAllocator; 2],
    command_list: ID3D12GraphicsCommandList,
    viewport: D3D12_VIEWPORT,
    scissor_rect: RECT,
    window: Arc<dyn WindowHandle>,
    width: u32,
    height: u32,
}

const FRAME_COUNT: usize = 2;

impl Renderer {
    pub fn new(window: Arc<dyn WindowHandle>) -> Result<Self> {
        let hwnd = HWND(window.get_hwnd() as _);

        // Enable debug layer in debug builds
        #[cfg(debug_assertions)]
        {
            let debug_controller: Option<ID3D12Debug> = unsafe { D3D12GetDebugInterface().ok() };
            if let Some(controller) = debug_controller {
                unsafe { controller.EnableDebugLayer() };
            }
        }

        // Create DXGI factory
        let factory: IDXGIFactory4 = unsafe { CreateDXGIFactory1()? };

        // Create device
        let adapter = Self::get_hardware_adapter(&factory)?;
        let device: ID3D12Device = unsafe { D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0)? };

        // Create command queue
        let command_queue = Self::create_command_queue(&device)?;

        // Create swap chain
        let (swap_chain, frame_index) = Self::create_swap_chain(&factory, &command_queue, hwnd)?;

        // Create render target views
        let (rtv_heap, rtv_descriptor_size, render_targets) = Self::create_render_targets(&device, &swap_chain)?;

        // Create command allocators
        let mut command_allocators = Vec::with_capacity(FRAME_COUNT);
        for _ in 0..FRAME_COUNT {
            let allocator: ID3D12CommandAllocator = unsafe {
                device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?
            };
            command_allocators.push(allocator);
        }
        let command_allocators: [ID3D12CommandAllocator; 2] = [
            command_allocators[0].clone(),
            command_allocators[1].clone(),
        ];

        // Create command list
        let command_list: ID3D12GraphicsCommandList = unsafe {
            device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &command_allocators[0], None)?
        };
        unsafe { command_list.Close()? };

        // Create fence
        let fence: ID3D12Fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? };
        let fence_value = 1;
        let fence_event = unsafe { windows::Win32::Foundation::CreateEventW(None, false, false, None)? };

        // Get window size for viewport
        let (width, height) = Self::get_window_size(hwnd);

        let viewport = D3D12_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: width as f32,
            Height: height as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };

        let mut scissor_rect = RECT::default();
        scissor_rect.left = 0;
        scissor_rect.top = 0;
        scissor_rect.right = width as i32;
        scissor_rect.bottom = height as i32;

        Ok(Self {
            device,
            command_queue,
            swap_chain,
            render_targets,
            rtv_heap,
            rtv_descriptor_size,
            frame_index,
            fence,
            fence_value,
            fence_event,
            command_allocators,
            command_list,
            viewport,
            scissor_rect,
            window,
            width,
            height,
        })
    }

    fn get_hardware_adapter(factory: &IDXGIFactory4) -> Result<IDXGIAdapter1> {
        unsafe {
            for i in 0.. {
                let adapter: Option<IDXGIAdapter1> = factory.EnumAdapters1(i);
                let Some(adapter) = adapter else { break };

                let desc = adapter.GetDesc1()?;
                // Skip software adapters
                if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 != 0 {
                    continue;
                }

                // Check if adapter supports D3D12
                if D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0).is_ok() {
                    return Ok(adapter);
                }
            }
        }
        anyhow::bail!("No suitable hardware adapter found");
    }

    fn create_command_queue(device: &ID3D12Device) -> Result<ID3D12CommandQueue> {
        let desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            Priority: D3D12_COMMAND_QUEUE_PRIORITY_NORMAL,
            Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
            NodeMask: 0,
        };
        Ok(unsafe { device.CreateCommandQueue(&desc)? })
    }

    fn create_swap_chain(
        factory: &IDXGIFactory4,
        command_queue: &ID3D12CommandQueue,
        hwnd: HWND,
    ) -> Result<(IDXGISwapChain3, u32)> {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: 0,
            Height: 0,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            Stereo: false,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: FRAME_COUNT as u32,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_UNSPECIFIED,
            Flags: 0,
        };

        let swap_chain1: IDXGISwapChain1 = unsafe {
            factory.CreateSwapChainForHwnd(command_queue, hwnd, &desc, None, None)?
        };

        let swap_chain: IDXGISwapChain3 = swap_chain1.cast()?;
        let frame_index = unsafe { swap_chain.GetCurrentBackBufferIndex() };

        // Disable Alt+Enter fullscreen toggle
        unsafe { factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)? };

        Ok((swap_chain, frame_index))
    }

    fn create_render_targets(
        device: &ID3D12Device,
        swap_chain: &IDXGISwapChain3,
    ) -> Result<(ID3D12DescriptorHeap, u32, Vec<ID3D12Resource>)> {
        // Create RTV descriptor heap
        let rtv_heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
            NumDescriptors: FRAME_COUNT as u32,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
            NodeMask: 0,
        };
        let rtv_heap: ID3D12DescriptorHeap = unsafe { device.CreateDescriptorHeap(&rtv_heap_desc)? };
        let rtv_descriptor_size = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) };

        // Create render targets for each back buffer
        let mut render_targets = Vec::with_capacity(FRAME_COUNT);
        let mut rtv_handle = unsafe { rtv_heap.GetCPUDescriptorHandleForHeapStart() };

        for i in 0..FRAME_COUNT {
            let resource: ID3D12Resource = unsafe { swap_chain.GetBuffer(i as u32)? };
            unsafe {
                device.CreateRenderTargetView(&resource, None, rtv_handle);
            }
            render_targets.push(resource);

            // Move to next descriptor
            rtv_handle.ptr += rtv_descriptor_size as usize;
        }

        Ok((rtv_heap, rtv_descriptor_size, render_targets))
    }

    fn get_window_size(hwnd: HWND) -> (u32, u32) {
        let mut rect = RECT::default();
        unsafe { GetClientRect(hwnd, &mut rect) };
        ((rect.right - rect.left) as u32, (rect.bottom - rect.top) as u32)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.width = width;
        self.height = height;

        // Wait for GPU to finish
        self.wait_for_gpu();

        // Release render targets
        self.render_targets.clear();

        // Resize swap chain
        unsafe {
            self.swap_chain.ResizeBuffers(
                FRAME_COUNT as u32,
                width,
                height,
                DXGI_FORMAT_R8G8B8A8_UNORM,
                0,
            ).ok();
        }

        // Recreate render targets
        let (_, _, render_targets) = Self::create_render_targets(&self.device, &self.swap_chain)
            .expect("Failed to recreate render targets");
        self.render_targets = render_targets;

        // Update viewport and scissor rect
        self.viewport.Width = width as f32;
        self.viewport.Height = height as f32;
        self.scissor_rect.right = width as i32;
        self.scissor_rect.bottom = height as i32;

        self.frame_index = unsafe { self.swap_chain.GetCurrentBackBufferIndex() };
    }

    pub fn render(&mut self) -> Result<()> {
        let frame_index = self.frame_index as usize;
        let command_allocator = &self.command_allocators[frame_index];

        // Reset command allocator and list
        unsafe { command_allocator.Reset()? };
        unsafe { self.command_list.Reset(command_allocator, None)? };

        // Set viewport and scissor rect
        unsafe {
            self.command_list.RSSetViewports(&[self.viewport]);
            self.command_list.RSSetScissorRects(&[self.scissor_rect]);
        }

        // Transition render target to RENDER_TARGET state
        let barrier = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: Some(self.render_targets[frame_index].clone()),
                    StateBefore: D3D12_RESOURCE_STATE_PRESENT,
                    StateAfter: D3D12_RESOURCE_STATE_RENDER_TARGET,
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                }),
            },
        };
        unsafe { self.command_list.ResourceBarrier(&[barrier]) };

        // Set render target
        let rtv_handle = self.get_rtv_handle(frame_index);
        unsafe { self.command_list.OMSetRenderTargets(&[rtv_handle], false, None) };

        // Clear render target
        let clear_color = [0.1, 0.1, 0.15, 1.0]; // Dark blue background
        unsafe { self.command_list.ClearRenderTargetView(rtv_handle, &clear_color, None) };

        // Transition back to PRESENT state
        let barrier = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: Some(self.render_targets[frame_index].clone()),
                    StateBefore: D3D12_RESOURCE_STATE_RENDER_TARGET,
                    StateAfter: D3D12_RESOURCE_STATE_PRESENT,
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                }),
            },
        };
        unsafe { self.command_list.ResourceBarrier(&[barrier]) };

        // Close and execute command list
        unsafe { self.command_list.Close()? };
        let command_lists: [Option<ID3D12CommandList>; 1] = [Some(self.command_list.clone().into())];
        unsafe { self.command_queue.ExecuteCommandLists(&command_lists) };

        // Present
        unsafe {
            let hr = self.swap_chain.Present(1, DXGI_PRESENT(0));
            hr.ok()?;
        };

        // Move to next frame
        self.move_to_next_frame();

        Ok(())
    }

    fn get_rtv_handle(&self, frame_index: usize) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        let mut handle = unsafe { self.rtv_heap.GetCPUDescriptorHandleForHeapStart() };
        handle.ptr += (frame_index * self.rtv_descriptor_size as usize) as usize;
        handle
    }

    fn move_to_next_frame(&mut self) {
        let frame_index = self.frame_index as usize;

        // Signal and increment fence value
        let fence_value = self.fence_value;
        unsafe { self.command_queue.Signal(&self.fence, fence_value).ok() };
        self.fence_value += 1;

        // Update frame index
        self.frame_index = unsafe { self.swap_chain.GetCurrentBackBufferIndex() };

        // Wait for next frame to be ready
        let next_frame_index = self.frame_index as usize;
        let next_fence_value = self.fence_value - 1;

        if unsafe { self.fence.GetCompletedValue() } < next_fence_value {
            unsafe { self.fence.SetEventOnCompletion(next_fence_value, self.fence_event).ok() };
            unsafe { windows::Win32::Foundation::WaitForSingleObject(self.fence_event, u32::MAX) };
        }
    }

    fn wait_for_gpu(&mut self) {
        let fence_value = self.fence_value;
        unsafe { self.command_queue.Signal(&self.fence, fence_value).ok() };
        self.fence_value += 1;

        if unsafe { self.fence.GetCompletedValue() } < fence_value {
            unsafe { self.fence.SetEventOnCompletion(fence_value, self.fence_event).ok() };
            unsafe { windows::Win32::Foundation::WaitForSingleObject(self.fence_event, u32::MAX) };
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.wait_for_gpu();
        unsafe { windows::Win32::Foundation::CloseHandle(self.fence_event).ok() };
    }
}