//! Isolated upload churn test. Real 8 MiB mapped D3D12 resources, synthetic
//! submission numbers. No game, display, or hardware GPU is needed.
use super::*;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter, IDXGIFactory4};

fn upload(device: &ID3D12Device) -> Made {
    let mut buffer: Option<ID3D12Resource> = None;
    let mut data = std::ptr::null_mut();
    // SAFETY: ordinary upload buffer, persistently mapped until its last
    // COM reference is dropped; the CPU never reads from it.
    unsafe {
        device.CreateCommittedResource(
            &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() },
            D3D12_HEAP_FLAG_NONE,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: COMPACT_ARENA,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_GENERIC_READ,
            None,
            &mut buffer,
        ).unwrap();
        let buffer = buffer.unwrap();
        buffer.Map(0, Some(&D3D12_RANGE::default()), Some(&mut data)).unwrap();
        Made { buffer, data: data.cast(), own: false, len: COMPACT_ARENA }
    }
}

fn pulses(device: &ID3D12Device, grace: bool) -> usize {
    let policy = Retention { keep: 2, compact: true, grace };
    let mut pool = Staging::new("test", |_, _| {});
    for _ in 0..2 {
        let a = pool.cut_with(ARENA_PIECE_MOST, upload(device)).ok().unwrap();
        let b = pool.cut(ARENA_PIECE_MOST).ok().unwrap();
        pool.taken(a.arena, 1);
        pool.taken(b.arena, 1);
    }
    let mut made = 0;
    for n in 1..=24 {
        // Two full arenas are still busy at each burst. The tail alone
        // can satisfy it without allocating. No GPU work is submitted.
        crate::host::tick();
        let number = 200 * n;
        let size = 128 << 10;
        let part = if pool.arenas.len() == 2 {
            made += 1;
            pool.cut_with(size, upload(device)).ok().unwrap()
        } else {
            pool.cut(size).ok().unwrap()
        };
        assert_eq!(part.arena, Some(2));
        // SAFETY: in bounds of this uniquely reserved mapped piece.
        unsafe { part.data.write_bytes(n as u8, size as usize) };
        assert!(pool.trim_idle(number, policy).is_empty()); // waiting for take
        pool.taken(part.arena, number);
        drop(part);
        assert!(pool.trim_idle(number - 1, policy).is_empty()); // in flight
        assert!(pool.trim_idle(number + 119, policy).is_empty());
        drop(pool.trim_idle(number + 120, policy));
        assert_eq!(pool.arenas.len(), if grace && n >= 2 { 3 } else { 2 });
    }
    // A fourth buffer still retires at the original boundary.
    if grace {
        let part = pool.cut_with(ARENA_PIECE_MOST, upload(device)).ok().unwrap();
        pool.taken(part.arena, 4900);
        drop(part);
        assert_eq!(pool.arenas.len(), 4);
        assert_eq!(pool.trim_idle(5050, policy).len(), 1);
    }
    drop(pool.trim_idle(5200, Retention { keep: 1, ..policy }));
    assert_eq!(pool.arenas.len(), 1);
    made
}

#[test]
#[ignore = "explicit standalone D3D12 WARP upload test"]
fn repeated_tail_pressure() {
    // SAFETY: create an isolated DXGI software adapter and D3D12 device.
    let device = unsafe {
        let factory = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)).unwrap();
        let adapter = factory.EnumWarpAdapter::<IDXGIAdapter>().unwrap();
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut device).unwrap();
        device.unwrap()
    };
    crate::host::now_ms();
    std::thread::sleep(std::time::Duration::from_millis(2));
    let baseline = pulses(&device, false);
    let candidate = pulses(&device, true);
    eprintln!("WARP: 24 short bursts, third arena allocations: baseline={baseline} grace={candidate}");
    assert_eq!((baseline, candidate), (24, 2));
}
