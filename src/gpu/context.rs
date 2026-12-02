use std::{sync::mpsc::channel, time::Instant};

use log::info;
use wgpu::{BufferDescriptor, BufferUsages, ComputePipelineDescriptor, DeviceDescriptor, Features, Instance, include_wgsl, util::{BufferInitDescriptor, DeviceExt}};

pub async fn run() -> Result<(), Box<dyn std::error::Error>>{
    let instance = Instance::default();
    let adapter = instance
        .request_adapter(&Default::default())
        .await
        .unwrap();
    
    let (device, queue) = adapter.request_device(
            &DeviceDescriptor {
                required_features: Features::TIMESTAMP_QUERY | Features::SHADER_INT64,
                ..Default::default()
            }
        )
        .await?;
    

    info!("Device is: {}", device.adapter_info().name);

    let shader = device.create_shader_module(include_wgsl!("../../shaders/compute.wgsl"));

    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some("Fluid lab test"),
        layout: None,
        module: &shader,
        entry_point: None,
        compilation_options: Default::default(),
        cache: Default::default(),
    });

    let mut input_data = (0..1_000_000u64).collect::<Vec<_>>();
    
    // Создаем пул на 2 метки: начало и конец
    let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("Timestamp Query Set"),
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });

    let input_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: Some("input"),
        contents: bytemuck::cast_slice(&input_data),
        usage: BufferUsages::COPY_DST | BufferUsages::STORAGE,
    });

    let output_buffer = device.create_buffer(&BufferDescriptor {
        label: Some("output"),
        size: input_buffer.size(),
        usage: BufferUsages::COPY_SRC | BufferUsages::STORAGE,
        mapped_at_creation: false,
    });

    let temp_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("temp"),
        size: input_buffer.size(),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let timestamp_resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("timestamp_resolve"),
        size: 16,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    let timestamp_readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("timestamp_readback"),
        size: 16,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
           wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output_buffer.as_entire_binding(),
            },
        ],
    });
    
    let mut encoder = device.create_command_encoder(&Default::default());

    {
        // We specified 64 threads per workgroup in the shader, so we need to compute how many
        // workgroups we need to dispatch.
        let num_dispatches = input_data.len().div_ceil(64) as u32;

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("square"),
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &query_set,
                beginning_of_pass_write_index: Some(0),
                end_of_pass_write_index: Some(1),
            }),
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(num_dispatches, 1, 1);
    }

    encoder.resolve_query_set(&query_set, 0..2, &timestamp_resolve, 0);

    encoder.copy_buffer_to_buffer(&timestamp_resolve, 0, &timestamp_readback, 0, 16);
    encoder.copy_buffer_to_buffer(&output_buffer, 0, &temp_buffer, 0, output_buffer.size());

    queue.submit([encoder.finish()]);

    {
        // The mapping process is async, so we'll need to create a channel to get
        // the success flag for our mapping
        let (tx, rx) = channel();
        let (t_tx, t_rx) = channel();

        // We send the success or failure of our mapping via a callback
        temp_buffer.map_async(wgpu::MapMode::Read, .., move |result| tx.send(result).unwrap());
        timestamp_readback.map_async(wgpu::MapMode::Read, .., move |result| t_tx.send(result).unwrap());

        // The callback we submitted to map async will only get called after the
        // device is polled or the queue submitted
        device.poll(wgpu::PollType::wait_indefinitely())?;

        // We check if the mapping was successful here
        rx.recv()??;
        t_rx.recv()??;

        // We then get the bytes that were stored in the buffer
        let output_data = temp_buffer.get_mapped_range(..)?;
        let timestamp_data = timestamp_readback.get_mapped_range(..)?;
        

        let timestamps: &[u64] = bytemuck::cast_slice(&timestamp_data);
        let ticks = timestamps[1].saturating_sub(timestamps[0]);
        let period_ns = queue.get_timestamp_period(); // Наносекунд на 1 тик

        let elapsed_ns = ticks as f64 * period_ns as f64;
        let elapsed_us = elapsed_ns / 1_000.0;
        log::info!("GPU end after {elapsed_us:.3} µs");

        // Now we have the data on the CPU we can do what ever we want to with it
        assert_eq!(cpu_square(&mut input_data), bytemuck::cast_slice(&output_data));
    }

    // We need to unmap the buffer to be able to use it again
    temp_buffer.unmap();

    log::info!("Success!");

    Ok(())
}

fn cpu_square(input: &mut Vec<u64>) -> &Vec<u64> {
    let start = Instant::now();

    for x in input.iter_mut() {
        *x = *x * *x;
    } 
    
    let elapsed = start.elapsed();
    let cpu_us = elapsed.as_secs_f64() * 1_000_000.0;
    log::info!("CPU end after {cpu_us:.3} µs");

    input
}

