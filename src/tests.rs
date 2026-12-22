use super::{multisampled_run, required_features};
use crate::core::{Rectangle, Transformation};
use crate::graphics::mesh::{Indexed, Mesh};
use crate::triangle::Item;

#[test]
fn bc_feature_policy() {
    let expected = if cfg!(feature = "texture-compression-bc") {
        wgpu::Features::TEXTURE_COMPRESSION_BC
    } else {
        wgpu::Features::empty()
    };
    assert_eq!(required_features(true), expected);
    assert_eq!(required_features(false), wgpu::Features::empty());
}

const OP_DECORATE: u32 = 71;
const OP_MEMBER_DECORATE: u32 = 72;
const OP_TYPE_POINTER: u32 = 32;
const OP_VARIABLE: u32 = 59;
const DECORATION_ARRAY_STRIDE: u32 = 6;
const DECORATION_OFFSET: u32 = 35;
const STORAGE_PRIVATE: u32 = 6;
const STORAGE_FUNCTION: u32 = 7;
const SPIRV_HEADER_WORDS: usize = 5;
const SPIRV_VERSION: (u8, u8) = (1, 6);
const SHADER_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shader");

struct Pipeline {
    files: &'static [&'static str],
    entries: &'static [(&'static str, naga::ShaderStage)],
}

const VERTEX_FRAGMENT: &[(&str, naga::ShaderStage)] = &[
    ("vs_main", naga::ShaderStage::Vertex),
    ("fs_main", naga::ShaderStage::Fragment),
];

const SOLID: &[(&str, naga::ShaderStage)] = &[
    ("solid_vs_main", naga::ShaderStage::Vertex),
    ("solid_fs_main", naga::ShaderStage::Fragment),
];

const GRADIENT: &[(&str, naga::ShaderStage)] = &[
    ("gradient_vs_main", naga::ShaderStage::Vertex),
    ("gradient_fs_main", naga::ShaderStage::Fragment),
];

const PIPELINES: &[Pipeline] = &[
    Pipeline {
        files: &["blit.wgsl"],
        entries: VERTEX_FRAGMENT,
    },
    Pipeline {
        files: &["vertex.wgsl", "image.wgsl"],
        entries: VERTEX_FRAGMENT,
    },
    Pipeline {
        files: &["color.wgsl", "quad.wgsl", "vertex.wgsl", "quad/solid.wgsl"],
        entries: SOLID,
    },
    Pipeline {
        files: &[
            "quad.wgsl",
            "vertex.wgsl",
            "quad/gradient.wgsl",
            "gradient.wgsl",
            "color.wgsl",
            "color/linear_rgb.wgsl",
        ],
        entries: GRADIENT,
    },
    Pipeline {
        files: &["triangle.wgsl", "triangle/solid.wgsl", "color.wgsl"],
        entries: SOLID,
    },
    Pipeline {
        files: &[
            "triangle.wgsl",
            "triangle/gradient.wgsl",
            "gradient.wgsl",
            "color.wgsl",
            "color/linear_rgb.wgsl",
        ],
        entries: GRADIENT,
    },
];

fn shader_files(dir: &std::path::Path, prefix: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name =
            format!("{prefix}{}", path.file_name().unwrap().to_string_lossy());
        if path.is_dir() {
            found.extend(shader_files(&path, &format!("{name}/")));
        } else {
            found.push(name);
        }
    }
    found
}

fn layout_variables(words: &[u32]) -> usize {
    let mut laid_out = std::collections::HashSet::new();
    let mut pointers = std::collections::HashMap::new();
    let mut hits = 0;
    let mut at = SPIRV_HEADER_WORDS;
    while at < words.len() {
        let count = (words[at] >> 16) as usize;
        let operands = &words[at + 1..at + count];
        match words[at] & 0xffff {
            OP_DECORATE if operands[1] == DECORATION_ARRAY_STRIDE => {
                let _ = laid_out.insert(operands[0]);
            }
            OP_MEMBER_DECORATE if operands[2] == DECORATION_OFFSET => {
                let _ = laid_out.insert(operands[0]);
            }
            OP_TYPE_POINTER
                if [STORAGE_PRIVATE, STORAGE_FUNCTION]
                    .contains(&operands[1]) =>
            {
                let _ = pointers.insert(operands[0], operands[2]);
            }
            OP_VARIABLE
                if [STORAGE_PRIVATE, STORAGE_FUNCTION]
                    .contains(&operands[2]) =>
            {
                hits += usize::from(
                    pointers
                        .get(&operands[0])
                        .is_some_and(|pointee| laid_out.contains(pointee)),
                );
            }
            _ => {}
        }
        at += count;
    }
    hits
}

#[test]
fn shaders_keep_layout_off_function_and_private_variables() {
    let dir = std::path::Path::new(SHADER_DIR);
    let mut offenders = Vec::new();
    for pipeline in PIPELINES {
        let source = pipeline
            .files
            .iter()
            .map(|file| std::fs::read_to_string(dir.join(file)).unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        let module = naga::front::wgsl::parse_str(&source).unwrap();
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap();
        let options = naga::back::spv::Options {
            lang_version: SPIRV_VERSION,
            force_loop_bounding: true,
            ..Default::default()
        };
        for (entry, stage) in pipeline.entries {
            let target = naga::back::spv::PipelineOptions {
                shader_stage: *stage,
                entry_point: (*entry).to_string(),
            };
            let words = naga::back::spv::write_vec(
                &module,
                &info,
                &options,
                Some(&target),
            )
            .unwrap();
            if layout_variables(&words) > 0 {
                offenders.push(format!("{:?} {entry}", pipeline.files));
            }
        }
    }
    assert!(offenders.is_empty(), "{offenders:?}");
}

#[test]
fn every_shader_file_is_in_the_layout_check() {
    let mut covered: Vec<String> = PIPELINES
        .iter()
        .flat_map(|pipeline| pipeline.files.iter().map(ToString::to_string))
        .collect();
    covered.sort();
    covered.dedup();
    let mut present = shader_files(std::path::Path::new(SHADER_DIR), "");
    present.sort();
    assert_eq!(covered, present);
}

fn mesh_layer(x: f32, y: f32) -> crate::Layer {
    let mut layer = crate::Layer::default();
    layer.bounds = Rectangle::new([x, y].into(), [10.0, 10.0].into());
    layer.triangles.push(Item::Group {
        transformation: Transformation::IDENTITY,
        meshes: vec![Mesh::Solid {
            buffers: Indexed {
                vertices: Vec::new(),
                indices: Vec::new(),
            },
            transformation: Transformation::IDENTITY,
            clip_bounds: Rectangle::INFINITE,
        }],
    });
    layer
}

#[test]
fn disjoint_mesh_layers_share_a_pass() {
    let screen = Rectangle::new([0.0, 0.0].into(), [100.0, 100.0].into());
    let layers = [
        mesh_layer(0.0, 0.0),
        crate::Layer::default(),
        mesh_layer(10.0, 0.0),
        mesh_layer(0.0, 10.0),
        mesh_layer(5.0, 5.0),
        mesh_layer(50.0, 50.0),
    ];

    let (run, end) = multisampled_run(&layers, screen, 1.0);

    assert_eq!(run.len(), 3);
    assert_eq!(end, 4);
}

#[test]
fn offscreen_mesh_layers_are_skipped() {
    let screen = Rectangle::new([0.0, 0.0].into(), [100.0, 100.0].into());
    let layers = [mesh_layer(200.0, 0.0), mesh_layer(0.0, 0.0)];

    let (run, end) = multisampled_run(&layers, screen, 1.0);

    assert_eq!(run.len(), 1);
    assert_eq!(end, 2);
}
