// src/components/FileUploadPanel.tsx
import React, { useCallback } from 'react';
import { open } from '@tauri-apps/api/dialog';

interface FileUploadPanelProps {
  onFileLoad: (path: string) => void;
  loading: boolean;
  error: string | null;
}

export const FileUploadPanel: React.FC<FileUploadPanelProps> = ({ onFileLoad, loading, error }) => {
  const handleClick = useCallback(async () => {
    const file = await open({
      filters: [{ name: 'APK Files', extensions: ['apk'] }],
    });

    if (file && typeof file === 'string') {
      onFileLoad(file);
    }
  }, [onFileLoad]);

  return (
    <div className="file-upload-panel">
      <div className="upload-container">
        <div className="upload-icon">📦</div>
        <h2>Load APK for Analysis</h2>
        <p className="upload-description">
          Select an Android APK file to analyze its structure, classes, methods, and dependencies.
        </p>

        <button 
          className="upload-btn"
          onClick={handleClick}
          disabled={loading}
        >
          {loading ? 'Analyzing...' : 'Select APK File'}
        </button>

        {error && <div className="error-message">{error}</div>}

        <div className="features-list">
          <h3>Features</h3>
          <ul>
            <li>✓ Full class structure analysis</li>
            <li>✓ Method signatures and complexity metrics</li>
            <li>✓ Interactive inheritance hierarchy</li>
            <li>✓ Call graph visualization</li>
            <li>✓ Manifest parsing and permissions</li>
            <li>✓ Cyclomatic complexity analysis</li>
            <li>✓ Dead code detection</li>
            <li>✓ Dataflow analysis</li>
          </ul>
        </div>
      </div>
    </div>
  );
};
