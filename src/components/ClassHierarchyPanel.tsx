// src/components/ClassHierarchyPanel.tsx
import React, { useState, useMemo } from 'react';

interface ClassHierarchyPanelProps {
  classes: any[];
  hierarchy: any;
  onClassSelect: (className: string) => void;
}

export const ClassHierarchyPanel: React.FC<ClassHierarchyPanelProps> = ({
  classes,
  hierarchy,
  onClassSelect,
}) => {
  const [expandedNodes, setExpandedNodes] = useState<Set<string>>(new Set());

  const hierarchyTree = useMemo(() => {
    const roots: any[] = [];
    const classMap = new Map(classes.map(c => [c.full_name, c]));

    // Find root classes (no super class or extends Object)
    for (const cls of classes) {
      if (!cls.super_class || cls.super_class === 'Ljava/lang/Object;') {
        roots.push(cls);
      }
    }

    // Sort by name for consistency
    roots.sort((a, b) => a.name.localeCompare(b.name));

    return roots;
  }, [classes]);

  const toggleNode = (className: string) => {
    const newExpanded = new Set(expandedNodes);
    if (newExpanded.has(className)) {
      newExpanded.delete(className);
    } else {
      newExpanded.add(className);
    }
    setExpandedNodes(newExpanded);
  };

  const getChildren = (className: string): any[] => {
    return classes.filter(c => c.super_class === className);
  };

  const renderNode = (cls: any, depth: number = 0): JSX.Element => {
    const children = getChildren(cls.full_name);
    const isExpanded = expandedNodes.has(cls.full_name);

    return (
      <div key={cls.full_name} className="hierarchy-node" style={{ marginLeft: `${depth * 20}px` }}>
        <div className="node-header">
          {children.length > 0 && (
            <button 
              className={`expand-btn ${isExpanded ? 'expanded' : ''}`}
              onClick={() => toggleNode(cls.full_name)}
            >
              ▶
            </button>
          )}
          {children.length === 0 && <span className="expand-placeholder">○</span>}
          
          <span 
            className={`node-name ${cls.is_interface ? 'interface' : cls.is_abstract ? 'abstract' : ''}`}
            onClick={() => onClassSelect(cls.full_name)}
          >
            {cls.name}
          </span>
          
          <span className="node-meta">
            {cls.methods.length} methods, {cls.fields.length} fields
          </span>
        </div>

        {isExpanded && children.map(child => renderNode(child, depth + 1))}
      </div>
    );
  };

  return (
    <div className="hierarchy-panel">
      <div className="panel-header">
        <h2>Class Inheritance Hierarchy</h2>
        <p className="panel-subtitle">{classes.length} classes total</p>
      </div>

      <div className="hierarchy-tree">
        {hierarchyTree.map(root => renderNode(root))}
      </div>
    </div>
  );
};
