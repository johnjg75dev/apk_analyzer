// src/App.tsx
import React, { useState, useCallback } from 'react';
import { FileUploadPanel } from './components/FileUploadPanel';
import { ClassHierarchyPanel } from './components/ClassHierarchyPanel';
import { CallGraphViewer } from './components/CallGraphViewer';
import { ManifestPanel } from './components/ManifestPanel';
import { CodeViewer } from './components/CodeViewer';
import { SearchPanel } from './components/SearchPanel';
import { StatisticsPanel } from './components/StatisticsPanel';
import { invoke } from '@tauri-apps/api/tauri';
import './App.css';

interface AnalysisData {
  classes: any[];
  call_graph: any;
  manifest: any;
  statistics: any;
}

export const App: React.FC = () => {
  const [analysisData, setAnalysisData] = useState<AnalysisData | null>(null);
  const [selectedClass, setSelectedClass] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<'overview' | 'hierarchy' | 'callgraph' | 'manifest' | 'code'>('overview');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleFileLoad = useCallback(async (filePath: string) => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<AnalysisData>('load_apk', { path: filePath });
      setAnalysisData(result);
      setActiveTab('overview');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error occurred');
    } finally {
      setLoading(false);
    }
  }, []);

  return (
    <div className="app">
      <header className="app-header">
        <h1>APK Reverse Engineering Suite</h1>
        <div className="header-subtitle">Advanced Static & Dynamic Analysis</div>
      </header>

      {!analysisData ? (
        <FileUploadPanel onFileLoad={handleFileLoad} loading={loading} error={error} />
      ) : (
        <div className="app-content">
          <nav className="tab-navigation">
            <button 
              className={`tab-btn ${activeTab === 'overview' ? 'active' : ''}`}
              onClick={() => setActiveTab('overview')}
            >
              Overview
            </button>
            <button 
              className={`tab-btn ${activeTab === 'hierarchy' ? 'active' : ''}`}
              onClick={() => setActiveTab('hierarchy')}
            >
              Class Hierarchy
            </button>
            <button 
              className={`tab-btn ${activeTab === 'callgraph' ? 'active' : ''}`}
              onClick={() => setActiveTab('callgraph')}
            >
              Call Graph
            </button>
            <button 
              className={`tab-btn ${activeTab === 'manifest' ? 'active' : ''}`}
              onClick={() => setActiveTab('manifest')}
            >
              Manifest
            </button>
            <button 
              className={`tab-btn ${activeTab === 'code' ? 'active' : ''}`}
              onClick={() => setActiveTab('code')}
            >
              Code View
            </button>
          </nav>

          <div className="tab-content">
            {activeTab === 'overview' && (
              <div className="overview-panel">
                <StatisticsPanel stats={analysisData.statistics} />
                <SearchPanel 
                  onClassSelect={setSelectedClass}
                  onTabChange={() => setActiveTab('code')}
                />
              </div>
            )}

            {activeTab === 'hierarchy' && (
              <ClassHierarchyPanel 
                classes={analysisData.classes}
                hierarchy={analysisData.call_graph}
                onClassSelect={setSelectedClass}
              />
            )}

            {activeTab === 'callgraph' && (
              <CallGraphViewer 
                callGraph={analysisData.call_graph}
                onMethodSelect={(method) => setSelectedClass(method)}
              />
            )}

            {activeTab === 'manifest' && (
              <ManifestPanel manifest={analysisData.manifest} />
            )}

            {activeTab === 'code' && selectedClass && (
              <CodeViewer 
                className={selectedClass}
                classes={analysisData.classes}
              />
            )}
          </div>
        </div>
      )}
    </div>
  );
};

export default App;
