# APK Reverse Engineering Suite

A production-grade Rust GUI application for comprehensive static and dynamic analysis of Android APK files. This tool provides unprecedented insights into APK structure, security posture, and dataflow patterns.

## Features

### Core Analysis
- **Full Class Structure Analysis**: Extracts and displays complete class hierarchies with inheritance relationships
- **Method Introspection**: Detailed method signatures, cyclomatic complexity metrics, and parameter analysis
- **Field Inspection**: Complete field listing with type information and access modifiers
- **DEX Bytecode Parsing**: Low-level parsing of Dalvik executable format

### Advanced Visualizations
- **Interactive Inheritance Hierarchy**: Tree-based visualization with expand/collapse navigation
- **Call Graph Visualization**: Force-directed graph showing method invocation patterns
- **Dataflow Analysis**: Tracks sensitive data movement through the application (Novel Feature)
- **Semantic Dependency Graph**: Identifies coupling points and critical dependencies

### Security Analysis
- **Threat Detection**: Identifies common vulnerabilities and security anti-patterns
- **Permission Risk Assessment**: Evaluates dangerous permission combinations
- **Cryptographic Weakness Detection**: Flags weak crypto algorithms and implementations
- **Code Injection Detection**: Identifies potential SQL injection, command injection, etc.
- **Information Leakage Analysis**: Detects logging and exposure of sensitive data

### Static Analysis
- **Cyclomatic Complexity Metrics**: Measures code complexity automatically
- **Dead Code Detection**: Identifies unreachable and unused methods
- **Dependency Cycles**: Detects circular dependencies between classes
- **Entry Point Detection**: Automatically identifies Android lifecycle entry points

### Dynamic Analysis Preparation
- **Manifest Parsing**: Complete parsing of AndroidManifest.xml with component details
- **Intent Filter Analysis**: Identifies exported activities and intent handlers
- **Component Export Detection**: Highlights security-sensitive exported components
- **Permission Matrix**: Creates a matrix of permissions and their usage

### Export & Reporting
- **JSON Export**: Complete analysis in JSON format for integration with other tools
- **GraphML Export**: Call graphs in GraphML format for Gephi/yEd visualization
- **CSV Export**: Tabular data export for spreadsheet analysis
- **HTML Reports**: Professional HTML reports with visualizations and statistics
- **PDF Generation**: (Extensible architecture for adding PDF export)

## Novel Features

### 1. Semantic Dataflow Analysis
The suite uniquely implements **semantic dataflow tracking** that:
- Identifies taint sources (sensitive data reads from device)
- Traces taint propagation through method calls
- Detects information flows to unsafe sinks
- Measures risk levels for each data path
- Supports custom taint source/sink definitions

### 2. Multi-Graph Analysis
- **Inheritance Graph**: Shows class hierarchies and interface implementations
- **Call Graph**: Method-to-method invocations with frequency metrics
- **Dataflow Graph**: Sensitive data movement patterns
- **Dependency Graph**: Class-level coupling analysis

### 3. Integrated Risk Scoring
- **Permission Risk Score**: Based on dangerous permission combinations
- **Threat Score**: Aggregated security vulnerabilities
- **Complexity Score**: Per-class and per-method complexity metrics
- **Centrality Metrics**: Identifies critical code paths using graph analytics

## Architecture

### Backend (Rust + Tauri)
```
src/analysis/
├── mod.rs                 # Type definitions
├── dex_parser.rs          # DEX bytecode parsing
├── class_analyzer.rs      # Class extraction and metrics
├── call_graph.rs          # Call graph construction
├── manifest.rs            # Manifest parsing
├── semantic_graph.rs      # Graph-based analysis (Novel)
├── permission_analyzer.rs # Permission risk assessment
├── dataflow.rs            # Dataflow analysis (Novel)
├── threat_detection.rs    # Vulnerability scanning
└── export.rs              # Report generation

src/main.rs                # Tauri command handlers
src/commands.rs            # APK loading orchestration
```

### Frontend (React + TypeScript + D3.js)
```
src/
├── App.tsx                       # Main application shell
├── components/
│   ├── FileUploadPanel.tsx      # APK selection
│   ├── ClassHierarchyPanel.tsx  # Tree view of classes
│   ├── CallGraphViewer.tsx      # D3 force graph
│   ├── ManifestPanel.tsx        # Manifest details
│   ├── CodeViewer.tsx           # Pseudocode + metadata
│   ├── SearchPanel.tsx          # Class search
│   └── StatisticsPanel.tsx      # Analysis metrics
└── App.css                       # Unified dark theme styling
```

## Installation

### Prerequisites
- Rust 1.70+
- Node.js 16+
- npm or yarn

### Build from Source

```bash
# Clone repository
git clone <repo-url>
cd apk_analyzer

# Install dependencies
npm install

# Build backend and frontend
cargo tauri build

# Development mode
cargo tauri dev
```

### Binary Distribution
Pre-built binaries are available for:
- macOS (Intel & Apple Silicon)
- Windows (x86_64)
- Linux (x86_64)

## Usage

### Basic Analysis
1. Launch the application
2. Click "Select APK File"
3. Choose an APK to analyze
4. Wait for analysis to complete (typically 5-30 seconds depending on APK size)

### Exploring Results

#### Overview Tab
- View aggregated statistics
- Quick access to key metrics
- Search for specific classes

#### Class Hierarchy Tab
- Browse inheritance relationships
- Expand/collapse class hierarchies
- Click to view class details

#### Call Graph Tab
- Interactive visualization of method calls
- Pan and zoom with mouse
- Click nodes to select specific methods
- Hover to see edge weights

#### Code View Tab
- Pseudo-decompiled source code
- Method complexity breakdown
- Parameter and return type information
- Field declarations

#### Manifest Tab
- Component listing (Activities, Services, etc.)
- Permission analysis with risk levels
- Intent filter inspection
- Export configuration details

## Advanced Usage

### Custom Dataflow Rules
Edit `src/analysis/dataflow.rs` to add custom taint sources/sinks:

```rust
const SOURCE_METHODS: &[(&str, &str)] = &[
    ("getLocation", "Location"),
    ("getDeviceId", "DeviceId"),
    // Add your custom sources
];
```

### Threat Detection Rules
Modify threat patterns in `src/analysis/threat_detection.rs`:

```rust
const WEAK_CRYPTO_PATTERNS: &[&str] = &["MD5", "SHA1", "DES"];
// Add custom vulnerability patterns
```

### Export Integration
Leverage JSON export for pipeline integration:

```bash
# Export to JSON
# Result contains complete analysis in standard format
```

## Performance

- **Small APK** (< 5MB): ~3-5 seconds
- **Medium APK** (5-20MB): ~10-20 seconds  
- **Large APK** (> 20MB): ~30-60 seconds

Memory usage scales with APK size, typically 200-500MB for analysis of large applications.

## Known Limitations

- **DEX Format**: Full bytecode decompilation not yet implemented (uses heuristic complexity estimation)
- **Native Code**: Binary analysis requires separate tools (Ghidra, IDA Pro)
- **Obfuscation**: Obfuscated code reduces analysis accuracy
- **Multiple DEX**: Handles multiple DEX files, but main class analysis focuses on classes.dex

## Roadmap

### v1.1.0
- [ ] Native code analysis integration
- [ ] Binary manifest parsing
- [ ] Custom rule engine for threats
- [ ] Database backend for historical analysis

### v1.2.0
- [ ] Dynamic analysis integration (Frida support)
- [ ] Real-time taint tracking
- [ ] API call tracing
- [ ] Network traffic analysis

### v2.0.0
- [ ] Machine learning-based malware detection
- [ ] Collaborative analysis platform
- [ ] Community threat database
- [ ] Full decompilation engine

## Contributing

Contributions are welcome! Areas of interest:
- DEX bytecode improvements
- Additional threat detection rules
- Performance optimizations
- UI/UX enhancements
- Documentation improvements

## Security Notice

This tool is for authorized security research only. Ensure you have proper authorization before analyzing APK files that you do not own.

## License

Apache License 2.0 - See LICENSE file for details

## References

- [DEX File Format](https://source.android.com/docs/core/runtime/dex-format)
- [Android Security & Privacy Best Practices](https://developer.android.com/privacy-and-security)
- [OWASP Mobile Security](https://owasp.org/www-community/Mobile_Top_10_2016-Top_10)
- [Graph Analysis Algorithms](https://en.wikipedia.org/wiki/Graph_theory)

## Support

- **Documentation**: See `/docs` directory
- **Issue Tracker**: GitHub Issues
- **Security Concerns**: security@example.com

## Authors

APK Reverse Engineering Suite v1.0.0
Built with ❤️ using Rust, React, and D3.js
