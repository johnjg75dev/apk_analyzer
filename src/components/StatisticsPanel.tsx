// src/components/StatisticsPanel.tsx
import React from 'react';

interface StatisticsPanelProps {
  stats: any;
}

export const StatisticsPanel: React.FC<StatisticsPanelProps> = ({ stats }) => {
  const metrics = [
    { label: 'Total Classes', value: stats.total_classes, icon: '📦' },
    { label: 'Total Methods', value: stats.total_methods, icon: '⚙️' },
    { label: 'Total Fields', value: stats.total_fields, icon: '📋' },
    { label: 'Entry Points', value: stats.entry_points, icon: '🎯' },
  ];

  return (
    <div className="statistics-panel">
      <h2>Analysis Summary</h2>
      
      <div className="metrics-grid">
        {metrics.map((metric) => (
          <div key={metric.label} className="metric-card">
            <div className="metric-icon">{metric.icon}</div>
            <div className="metric-value">{metric.value}</div>
            <div className="metric-label">{metric.label}</div>
          </div>
        ))}
      </div>

      <div className="complexity-section">
        <h3>Complexity Metrics</h3>
        <div className="complexity-stats">
          <div className="stat-row">
            <span className="label">Average Cyclomatic Complexity:</span>
            <span className="value">{stats.avg_complexity.toFixed(2)}</span>
          </div>
          <div className="stat-row">
            <span className="label">Maximum Complexity:</span>
            <span className={`value ${stats.max_complexity > 20 ? 'high' : ''}`}>
              {stats.max_complexity.toFixed(2)}
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
