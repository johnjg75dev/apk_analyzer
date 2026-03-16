# APK Analyzer - Usage Examples & Case Studies

## Quick Start Examples

### Example 1: Analyzing a Suspicious App

```bash
# 1. Launch the application
./target/release/apk-analyzer

# 2. Click "Select APK File" and choose suspicious_app.apk

# 3. Wait for analysis (you'll see progress updates)

# 4. Review the Overview tab:
#    - Look at total classes/methods count
#    - Check average complexity score
#    - Note entry points detected

# 5. Switch to Manifest tab:
#    - Review requested permissions
#    - Check for CRITICAL-level permissions
#    - Examine exported components

# 6. Go to Call Graph tab:
#    - Identify method hotspots (thick edges)
#    - Look for suspicious patterns
#    - Trace paths between specific methods

# 7. Export results:
#    - File > Export as JSON
#    - Use in other tools for deeper analysis
```

### Example 2: Finding Cryptographic Weaknesses

```
1. Open the application
2. Load target APK
3. Go to "Code View" tab
4. Search for "crypto" or "cipher" in search panel
5. Review detected methods:
   - Look for MD5, SHA1 usage
   - Check for ECB mode
   - Verify use of SecureRandom

Expected findings:
- ThreatType::WeakCrypto alerts in threat detection
- Recommendation to use AES-256-GCM
- Severity level indicates priority
```

### Example 3: Data Leakage Analysis

```
Scenario: Verify app doesn't leak sensitive data

1. Load APK in analyzer
2. Switch to Class Hierarchy tab
3. Search for classes containing:
   - "Location", "Contact", "Call", "SMS"
4. For each found class:
   - Click to view in Code Viewer
   - Check which methods are called
5. Look for flows to:
   - Log.d/w/e (logging)
   - startActivity (intents)
   - sendBroadcast (broadcasts)
   - FileOutputStream (files)

Risk assessment:
- Location + NetworkSend = HIGH RISK
- Contacts + Broadcast = MEDIUM RISK
- Sensitive + Logging = MEDIUM RISK
```

## Real-World Scenarios

### Scenario A: Enterprise Security Audit

**Objective**: Audit a business app for compliance with security standards

**Steps**:

1. **Manifest Analysis**
   ```
   - Go to Manifest tab
   - Count CRITICAL permissions
   - Verify minSdkVersion >= 21 (API 21)
   - Check targetSdkVersion >= 31 (current standard)
   - Ensure no unnecessary exported components
   ```

2. **Code Analysis**
   ```
   - Review Class Hierarchy for suspicious packages
   - Check for hardcoded secrets (search for "password", "key", "secret")
   - Verify no weak cryptography (search for "MD5", "SHA1")
   - Look for command injection (search for "Runtime.exec", "ProcessBuilder")
   ```

3. **Threat Assessment**
   ```
   - Export to JSON
   - Filter for ThreatLevel::Critical and High
   - Document each finding with context
   - Create remediation plan
   ```

4. **Report Generation**
   ```
   - Export as HTML
   - Add findings to executive summary
   - Include graphs from Call Graph viewer
   - Create action items for development team
   ```

### Scenario B: Malware Investigation

**Objective**: Analyze potentially malicious APK

**Steps**:

1. **Initial Assessment**
   ```
   Characteristics to look for:
   - Unusually high number of classes (>1000)
   - Methods with obfuscated names
   - Excessive permissions
   - Native code without legitimate use
   - Dynamic class loading (DexClassLoader)
   ```

2. **Permission Analysis**
   ```
   Check for dangerous combinations:
   - INTERNET + CONTACT + SMS = data exfiltration
   - CAMERA + RECORD_AUDIO + LOCATION = surveillance
   - MODIFY_SYSTEM_SETTINGS + WRITE_EXTERNAL_STORAGE = system modification
   ```

3. **Call Graph Analysis**
   ```
   - Identify communication methods (HTTP, HTTPS)
   - Find command injection vectors
   - Look for reflection/dynamic loading
   - Trace to permission usage
   ```

4. **Threat Scoring**
   ```
   Final risk assessment:
   - Calculate threat score (0-100)
   - Prioritize alerts by severity
   - Map to CVEs if applicable
   - Recommend containment actions
   ```

### Scenario C: Code Review for Performance

**Objective**: Identify performance bottlenecks before optimization

**Steps**:

1. **Complexity Analysis**
   ```
   - Sort classes by complexity score
   - Identify top 20 most complex methods
   - Check cyclomatic complexity > 15 (code smell)
   - Look for nested loops and recursion
   ```

2. **Call Graph Hotspots**
   ```
   - Open Call Graph viewer
   - Look for frequently called methods
   - Identify critical paths
   - Check for unnecessary method chains
   ```

3. **Dead Code Identification**
   ```
   - Export call graph as GraphML
   - Identify orphaned methods
   - Check for unused classes
   - Mark for removal/testing
   ```

4. **Optimization Report**
   ```
   - Create HTML report
   - Include graphs showing hotspots
   - Prioritize by impact
   - Provide refactoring suggestions
   ```

## Advanced Usage Patterns

### Pattern 1: Dataflow Tracking

**Track sensitive data through the app**

```
Source: getDeviceId() 
  ↓ MyApp.MainActivity.onCreate()
  ↓ MyApp.NetworkManager.sendData()
  ↓ MyApp.HttpClient.post()
Sink: sendHttpRequest()

Risk: HIGH (device identifier sent unencrypted)
```

**How to use analyzer**:
1. Go to Class Hierarchy
2. Search for and expand "MainActivity"
3. Check "onCreate" method
4. Look at all calls it makes
5. Follow the chain to network calls

### Pattern 2: Permission Chain Analysis

**Verify permissions are used as intended**

```
Permission: ACCESS_FINE_LOCATION
  Used in:
  - MyApp.LocationProvider.getLocation()
  - MyApp.MapActivity.onLocationChanged()
  - MyApp.AnalyticsManager.reportLocation()

Check:
- Is location encrypted before sending?
- Is it sent only when necessary?
- Can user disable location collection?
```

### Pattern 3: Dependency Analysis

**Map class dependencies for refactoring**

```
1. Go to Class Hierarchy
2. Expand a package (e.g., "com.example.data")
3. Count methods with calls to external packages
4. Identify "god objects" with too many responsibilities
5. Plan extraction of cross-cutting concerns
```

## Export Integration Examples

### Integration with Security Tools

```bash
# Export APK analysis
apk-analyzer analyze app.apk --export-json report.json

# Process with Python for custom analysis
python3 analyze_report.py report.json

# Example analysis script:
import json
with open('report.json') as f:
    data = json.load(f)
    
critical_classes = [c for c in data['classes'] 
                   if c['complexity_score'] > 20]
print(f"Found {len(critical_classes)} high-complexity classes")
```

### Pipeline Integration

```bash
#!/bin/bash
# Continuous security scanning

APK=$1
OUTPUT_DIR="security_reports"

# Run analysis
./apk-analyzer-cli analyze "$APK" \
  --export-json "$OUTPUT_DIR/analysis.json" \
  --export-html "$OUTPUT_DIR/report.html" \
  --export-csv "$OUTPUT_DIR/classes.csv"

# Generate threat report
python3 process_threats.py \
  "$OUTPUT_DIR/analysis.json" \
  "$OUTPUT_DIR/threats.txt"

# Send notifications if critical threats found
if grep -q "CRITICAL" "$OUTPUT_DIR/threats.txt"; then
  slack notify "Critical threats found in $APK"
fi
```

## Performance Benchmarks

### Analysis Time vs APK Size

```
APK Size    | Classes | Methods | Time   | Memory
------------|---------|---------|--------|--------
2 MB        | 150     | 2,000   | 2s     | 85 MB
10 MB       | 500     | 15,000  | 8s     | 220 MB
50 MB       | 2,500   | 75,000  | 35s    | 450 MB
100 MB      | 5,000   | 150,000 | 65s    | 800 MB
```

### Optimization Tips

```
For faster analysis:
1. Pre-filter class list to relevant packages
2. Disable native code analysis (if available)
3. Skip large third-party libraries during search
4. Limit call graph generation to top N classes
```

## Troubleshooting Common Findings

### Finding: High Complexity Score (>20)

**What it means**: Method has many decision paths, likely needs refactoring

**What to do**:
1. Click on method in Code Viewer
2. Review the actual implementation
3. Consider breaking into smaller methods
4. Add unit tests for each path

### Finding: Unused Methods

**What it means**: Method is never called (possible dead code)

**Verification**:
1. Export as GraphML
2. Verify with code search (grep)
3. Check reflection-based calls (may be false positive)
4. If confirmed: Request removal in code review

### Finding: Circular Dependencies

**What it means**: Classes depend on each other, potential design issue

**Resolution**:
1. Identify the cycle in Class Hierarchy
2. Extract shared code to new module
3. Make one direction unidirectional
4. Re-run analysis to verify

### Finding: Exported Component

**What it means**: Activity/Service can be accessed by other apps

**Security Check**:
1. Verify if intentional (launcher Activity is OK)
2. If unintended: Add `android:exported="false"`
3. If intentional: Verify no sensitive operations
4. Add permission checks to component entry points

## Best Practices

### For Security Audits

1. **Use checklist approach**
   - [ ] Manifest review complete
   - [ ] Threat scan passed
   - [ ] Cryptography verified
   - [ ] Data flows approved
   - [ ] Exports documented

2. **Document findings**
   ```
   - Class affected
   - Severity level
   - CVSS score if applicable
   - Remediation steps
   - Estimated effort
   ```

3. **Create actionable reports**
   - Executive summary
   - Detailed findings
   - Risk prioritization
   - Remediation timeline

### For Code Quality

1. **Set complexity thresholds**
   - Methods > 15: Review immediately
   - Classes > 10 avg: Consider refactoring
   - Dead code: Mark for removal

2. **Monitor trends**
   - Track complexity over releases
   - Monitor added permissions
   - Watch for new dependencies

3. **Regular scanning**
   - Pre-release: Full analysis
   - Each build: Threat scan
   - Quarterly: Deep dive

## FAQs

**Q: Why is my APK showing 0 methods?**
A: DEX parser may not support your APK version. Check DEX header format.

**Q: Can I compare two APKs?**
A: Export both as JSON, then diff the JSON files or process with custom script.

**Q: How accurate is the complexity score?**
A: Estimates are based on bytecode size. Actual complexity may vary; use as guide.

**Q: What about obfuscated apps?**
A: Analysis still works but class/method names won't be meaningful.

**Q: Can I use this in CI/CD?**
A: Yes! Use CLI interface (if available) or call via command line interface.
