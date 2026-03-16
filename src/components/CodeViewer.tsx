// src/components/CodeViewer.tsx
import React, { useMemo } from 'react';

interface CodeViewerProps {
  className: string;
  classes: any[];
}

export const CodeViewer: React.FC<CodeViewerProps> = ({ className, classes }) => {
  const classInfo = useMemo(() => {
    return classes.find(c => c.full_name === className);
  }, [className, classes]);

  if (!classInfo) {
    return <div className="code-viewer">Class not found</div>;
  }

  const generatePseudoCode = (): string => {
    let code = `// File: ${classInfo.source_file || 'Unknown'}\n`;
    code += `package ${classInfo.package};\n\n`;

    // Class declaration
    const modifiers = [];
    if (classInfo.is_abstract) modifiers.push('abstract');
    if (classInfo.is_final) modifiers.push('final');
    
    const classKeyword = classInfo.is_interface ? 'interface' : 'class';
    code += `${modifiers.length > 0 ? modifiers.join(' ') + ' ' : ''}${classKeyword} ${classInfo.name}`;

    if (classInfo.super_class && classInfo.super_class !== 'Ljava/lang/Object;') {
      const superName = classInfo.super_class.replace(/^L/, '').replace(/;$/, '').split('/').pop();
      code += ` extends ${superName}`;
    }

    if (classInfo.interfaces.length > 0) {
      const interfaces = classInfo.interfaces
        .map((i: string) => i.replace(/^L/, '').replace(/;$/, '').split('/').pop())
        .join(', ');
      code += ` implements ${interfaces}`;
    }

    code += ` {\n\n`;

    // Fields
    if (classInfo.fields.length > 0) {
      code += `    // Fields\n`;
      for (const field of classInfo.fields) {
        const modifiers = [];
        if (field.is_static) modifiers.push('static');
        if (field.is_final) modifiers.push('final');
        const mods = modifiers.length > 0 ? modifiers.join(' ') + ' ' : '';
        code += `    ${mods}${field.type_name} ${field.name};\n`;
      }
      code += `\n`;
    }

    // Methods
    if (classInfo.methods.length > 0) {
      code += `    // Methods\n`;
      for (const method of classInfo.methods) {
        const modifiers = [];
        if (method.is_abstract) modifiers.push('abstract');
        if (method.is_static) modifiers.push('static');
        if (method.is_final) modifiers.push('final');
        if (method.is_native) modifiers.push('native');

        const mods = modifiers.length > 0 ? modifiers.join(' ') + ' ' : '';
        const params = method.parameters.map((p: any) => `${p.type_name} ${p.name}`).join(', ');
        
        code += `    ${mods}${method.return_type} ${method.name}(${params})`;
        
        if (method.is_native || method.is_abstract) {
          code += `;\n`;
        } else {
          code += ` {\n        // Cyclomatic complexity: ${method.cyclomatic_complexity}\n`;
          code += `        // Bytecode size: ${method.bytecode_size} bytes\n`;
          if (method.calls.length > 0) {
            code += `        // Calls ${method.calls.length} method(s)\n`;
          }
          code += `    }\n`;
        }
      }
    }

    code += `}\n`;
    return code;
  };

  const pseudoCode = generatePseudoCode();

  return (
    <div className="code-viewer">
      <div className="code-header">
        <h2>{classInfo.name}</h2>
        <span className="complexity-badge">
          Avg Complexity: {classInfo.complexity_score.toFixed(2)}
        </span>
      </div>

      <div className="code-stats">
        <div className="stat">
          <span className="stat-label">Methods:</span>
          <span className="stat-value">{classInfo.methods.length}</span>
        </div>
        <div className="stat">
          <span className="stat-label">Fields:</span>
          <span className="stat-value">{classInfo.fields.length}</span>
        </div>
        <div className="stat">
          <span className="stat-label">Type:</span>
          <span className="stat-value">
            {classInfo.is_interface ? 'Interface' : classInfo.is_abstract ? 'Abstract' : 'Class'}
          </span>
        </div>
      </div>

      <pre className="code-content">
        <code>{pseudoCode}</code>
      </pre>

      <div className="code-methods">
        <h3>Methods Detail</h3>
        <table className="methods-table">
          <thead>
            <tr>
              <th>Name</th>
              <th>Signature</th>
              <th>Complexity</th>
              <th>Calls</th>
              <th>Size</th>
            </tr>
          </thead>
          <tbody>
            {classInfo.methods.map((method: any, idx: number) => (
              <tr key={idx}>
                <td className="method-name">{method.name}</td>
                <td className="method-sig"><code>{method.signature}</code></td>
                <td className="complexity">
                  <span className={`complexity-${method.cyclomatic_complexity > 10 ? 'high' : 'normal'}`}>
                    {method.cyclomatic_complexity}
                  </span>
                </td>
                <td className="calls">{method.calls.length}</td>
                <td className="size">{method.bytecode_size}B</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
