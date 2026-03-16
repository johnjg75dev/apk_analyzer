// src/components/ManifestPanel.tsx
import React, { useState } from 'react';

interface ManifestPanelProps {
  manifest: any;
}

export const ManifestPanel: React.FC<ManifestPanelProps> = ({ manifest }) => {
  const [expandedSections, setExpandedSections] = useState<Set<string>>(
    new Set(['basic', 'permissions'])
  );

  const toggleSection = (section: string) => {
    const newExpanded = new Set(expandedSections);
    if (newExpanded.has(section)) {
      newExpanded.delete(section);
    } else {
      newExpanded.add(section);
    }
    setExpandedSections(newExpanded);
  };

  const renderSection = (title: string, key: string, content: JSX.Element) => (
    <div className="manifest-section">
      <h3 onClick={() => toggleSection(key)} className="section-header">
        <span className="toggle">{expandedSections.has(key) ? '▼' : '▶'}</span>
        {title}
      </h3>
      {expandedSections.has(key) && <div className="section-content">{content}</div>}
    </div>
  );

  return (
    <div className="manifest-panel">
      <div className="panel-header">
        <h2>AndroidManifest.xml</h2>
      </div>

      {renderSection('Basic Information', 'basic',
        <div className="manifest-info">
          <div className="info-row">
            <span className="label">Package:</span>
            <code>{manifest.package_name}</code>
          </div>
          <div className="info-row">
            <span className="label">Version:</span>
            <span>{manifest.version_name} (code: {manifest.version_code})</span>
          </div>
          <div className="info-row">
            <span className="label">Target SDK:</span>
            <span>{manifest.target_sdk}</span>
          </div>
          <div className="info-row">
            <span className="label">Min SDK:</span>
            <span>{manifest.min_sdk}</span>
          </div>
        </div>
      )}

      {manifest.permissions && manifest.permissions.length > 0 && 
        renderSection(`Permissions (${manifest.permissions.length})`, 'permissions',
          <div className="permissions-list">
            {manifest.permissions.map((perm: any, idx: number) => (
              <div key={idx} className={`permission-item level-${perm.protection_level}`}>
                <span className="perm-name">{perm.name.replace('android.permission.', '')}</span>
                <span className="perm-level">{perm.protection_level}</span>
              </div>
            ))}
          </div>
        )
      }

      {manifest.activities && manifest.activities.length > 0 &&
        renderSection(`Activities (${manifest.activities.length})`, 'activities',
          <div className="components-list">
            {manifest.activities.map((act: any, idx: number) => (
              <div key={idx} className="component-item">
                <div className="component-name">{act.name}</div>
                {act.intent_filters && act.intent_filters.length > 0 && (
                  <div className="intent-filters">
                    {act.intent_filters.map((filter: any, fi: number) => (
                      <div key={fi} className="intent-filter">
                        {filter.actions.map((action: string, ai: number) => (
                          <span key={ai} className="action">{action}</span>
                        ))}
                      </div>
                    ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        )
      }

      {manifest.services && manifest.services.length > 0 &&
        renderSection(`Services (${manifest.services.length})`, 'services',
          <div className="components-list">
            {manifest.services.map((svc: any, idx: number) => (
              <div key={idx} className="component-item">
                <div className="component-name">{svc.name}</div>
              </div>
            ))}
          </div>
        )
      }
    </div>
  );
};
