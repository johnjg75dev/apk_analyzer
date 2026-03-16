# Project Structure & Setup Guide

## Directory Organization

```
apk-analyzer/
├── Cargo.toml                          # Rust dependencies and workspace
├── Cargo.lock                          # Locked dependency versions
├── package.json                        # Node.js dependencies
├── tsconfig.json                       # TypeScript configuration
├── vite.config.ts                      # Vite build configuration
├── README.md                           # Main documentation
│
├── src/                                # Rust source code
│   ├── main.rs                         # Tauri event handlers
│   ├── commands.rs                     # Command handlers for APK loading
│   ├── analysis/                       # Analysis module
│   │   ├── mod.rs                      # Type definitions and exports
│   │   ├── dex_parser.rs               # DEX format parser
│   │   ├── class_analyzer.rs           # Class metrics and analysis
│   │   ├── call_graph.rs               # Call graph construction
│   │   ├── manifest.rs                 # Manifest XML parsing
│   │   ├── semantic_graph.rs           # Novel graph-based analysis
│   │   ├── permission_analyzer.rs      # Permission risk assessment
│   │   ├── dataflow.rs                 # Dataflow tracking (Novel)
│   │   ├── threat_detection.rs         # Vulnerability scanning
│   │   └── export.rs                   # Report generation
│   │
│   ├── App.tsx                         # React main component
│   ├── App.css                         # Global styling (dark theme)
│   │
│   └── components/                     # React components
│       ├── FileUploadPanel.tsx         # APK selection UI
│       ├── ClassHierarchyPanel.tsx     # Tree-based class browser
│       ├── CallGraphViewer.tsx         # D3 force graph visualization
│       ├── ManifestPanel.tsx           # Manifest details panel
│       ├── CodeViewer.tsx              # Decompiled code viewer
│       ├── SearchPanel.tsx             # Full-text class search
│       └── StatisticsPanel.tsx         # Analysis metrics display
│
├── src-tauri/                          # Tauri configuration
│   ├── tauri.conf.json                 # Tauri app configuration
│   ├── build.rs                        # Build script
│   └── icons/                          # Application icons
│       ├── 32x32.png
│       ├── 128x128.png
│       ├── icon.icns                   # macOS icon
│       └── icon.ico                    # Windows icon
│
├── dist/                               # Generated frontend build (after vite build)
└── target/                             # Generated Rust binaries (after cargo build)
```

## Setup Instructions

### 1. Prerequisites Installation

#### macOS
```bash
# Using Homebrew
brew install rustup node

# Install Rust
rustup-init

# Verify installations
rustc --version
node --version
npm --version
```

#### Windows (PowerShell as Administrator)
```powershell
# Install Rust from https://rustup.rs/
# Install Node.js LTS from https://nodejs.org/

# Verify
rustc --version
node --version
```

#### Linux (Ubuntu/Debian)
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install Node.js
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt-get install -y nodejs

# Install system dependencies for Tauri
sudo apt-get install -y libwebkit2gtk-4.0-dev build-essential curl wget libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

### 2. Clone and Install

```bash
# Clone repository
git clone https://github.com/yourusername/apk-analyzer.git
cd apk-analyzer

# Install Rust dependencies (builds Cargo.lock)
cargo fetch

# Install Node.js dependencies
npm install

# Verify setup
cargo --version
npm list react
```

### 3. Development Setup

```bash
# Terminal 1: Start Vite dev server (frontend)
npm run dev
# Runs on http://localhost:5173

# Terminal 2: Start Tauri dev environment (backend + frontend)
npm run tauri dev
# Opens app window with hot-reload enabled
```

### 4. Production Build

```bash
# Build for your platform
npm run build

# Creates:
# - dist/          # Optimized frontend bundle
# - target/release # Compiled Rust binary

# For specific platform:
# macOS:   ./src-tauri/target/release/bundle/macos/apk-analyzer.app
# Windows: ./src-tauri/target/release/apk-analyzer.exe
# Linux:   ./src-tauri/target/release/bundle/appimage/apk-analyzer.AppImage
```

## Architecture Details

### Data Flow

```
APK File
  ↓
[Tauri File Dialog] ← User interaction
  ↓
load_apk command → Rust backend
  ↓
[DexParser] Extracts DEX structure
  ↓
[ClassAnalyzer] Computes metrics
  ↓
[CallGraphBuilder] Builds invocation graph
  ↓
[ThreatDetector] Scans for vulnerabilities
  ↓
AnalysisResult (JSON)
  ↓
[React State] Receives and displays
  ↓
User UI Components render data
```

### Type System

#### Core Analysis Types
- `ClassInfo`: Complete class definition with methods/fields
- `MethodInfo`: Method signature, complexity, calls
- `FieldInfo`: Field type and access modifiers
- `CallGraph`: Nodes (methods) and edges (invocations)
- `AndroidManifest`: Component and permission info

#### Analysis Outputs
- `AnalysisResult`: Top-level result containing all analysis data
- `AnalysisStats`: Aggregated metrics and statistics
- `ThreatAlert`: Individual security issue with severity

#### Graph Structures
- `SemanticNode`: Node in semantic graph with metrics
- `SemanticEdge`: Edge with type and strength
- `DataFlowEdge`: Data movement from source to sink

### Commands (Tauri -> Rust)

```typescript
// Frontend calls these Rust functions via Tauri
invoke('load_apk', { path: string })                    // Main analysis
invoke('get_class_details', { class_name: string })      // Class info
invoke('search_classes', { query: string })              // Search
invoke('get_call_graph', {})                            // Full call graph
invoke('get_manifest', {})                              // Manifest details
invoke('get_statistics', {})                            // Analysis stats
invoke('trace_call_path', { from: string, to: string }) // Path finding
invoke('get_inheritance_hierarchy', {})                 // Hierarchy
```

## Performance Optimization Tips

### Analysis Performance
1. **Limit Class Set**: Filter to user-relevant packages
2. **Incremental Analysis**: Cache results for repeated runs
3. **Parallel Processing**: Use Rayon for method analysis
4. **Memory Management**: Stream DEX parsing for large files

### Rendering Performance
1. **Graph Limiting**: Display only top 500 methods in call graph
2. **Lazy Loading**: Load class details on demand
3. **Virtual Scrolling**: Implement for large class lists
4. **Debouncing**: Search queries with 300ms delay

### Build Optimization
```bash
# Release build with optimizations
RUSTFLAGS="-C target-cpu=native -C lto=fat" npm run build

# Profile with Cargo
cargo flamegraph --bin apk-analyzer
```

## Debugging

### Rust Backend
```bash
# Enable debug logging
RUST_LOG=debug npm run tauri dev

# Inspect with Rust debugger
rust-lldb ./target/debug/apk-analyzer
```

### Frontend/React
```bash
# React DevTools in Tauri window
npm install @tauri-apps/plugin-cli

# Chrome DevTools
npm run tauri dev # Open in Tauri dev mode, F12 for devtools
```

### Network Inspection
```bash
# Add to src/main.rs
println!("Received: {:?}", analysis);
```

## Extending the Application

### Adding New Analysis

1. **Create analysis module** in `src/analysis/`
2. **Define types** in `src/analysis/mod.rs`
3. **Create command handler** in `src/main.rs`
4. **Add React component** in `src/components/`
5. **Integrate into UI** in `src/App.tsx`

### Adding New Threat Rules

Edit `src/analysis/threat_detection.rs`:

```rust
fn detect_custom_threat(class: &ClassInfo) -> Vec<ThreatAlert> {
    let mut alerts = Vec::new();
    
    // Your detection logic
    
    alerts
}
```

Then call from `scan()` method.

### Custom Export Formats

Add to `src/analysis/export.rs`:

```rust
pub fn export_custom(analysis: &AnalysisResult) -> Result<String> {
    // Your export logic
    Ok(result)
}
```

## Testing

```bash
# Run Rust tests
cargo test

# Run React tests (if configured with Jest)
npm test

# Integration testing
npm run tauri build
./path/to/app test.apk
```

## Deployment

### macOS Distribution
```bash
# Notarization required for distribution
# See: https://tauri.app/en/guides/distribution/sign-macos/

# Build and sign
npm run tauri build

# Notarize with Apple
xcrun altool --notarize-app -f app.dmg ...
```

### Windows Distribution
```bash
# Sign executable (optional but recommended)
signtool sign /f cert.pfx /p password ...
```

### Linux Distribution
```bash
# AppImage created automatically
# Test on different distributions:
./src-tauri/target/release/bundle/appimage/apk-analyzer.AppImage
```

## Troubleshooting

### Common Issues

**Issue**: `cargo build` fails with WebKit errors
```bash
# Solution: Install system dependencies
# Ubuntu: sudo apt-get install libwebkit2gtk-4.0-dev
# macOS: brew install webkit2gtk
```

**Issue**: Vite dev server not hot-reloading
```bash
# Solution: Check port availability
lsof -i :5173  # Kill process if needed
```

**Issue**: APK analysis hangs on large files
```bash
# Solution: Reduce class limit or increase timeout in commands.rs
const MAX_CLASSES: usize = 5000;
```

**Issue**: Manifest parsing fails
```bash
# Solution: Some APKs have binary manifest
# Add binary manifest parser in manifest.rs
```

## Contributing Guidelines

1. Fork the repository
2. Create feature branch: `git checkout -b feature/amazing-feature`
3. Commit changes: `git commit -m 'Add amazing feature'`
4. Push to branch: `git push origin feature/amazing-feature`
5. Open Pull Request

## Future Enhancements

- [ ] WebAssembly backend for browser-based analysis
- [ ] Cloud integration for batch processing
- [ ] Machine learning vulnerability classification
- [ ] Automated remediation suggestions
- [ ] Team collaboration features
- [ ] CI/CD pipeline integration
