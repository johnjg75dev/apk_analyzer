// src/components/SearchPanel.tsx
import React, { useState, useCallback, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';

interface SearchPanelProps {
  onClassSelect: (className: string) => void;
  onTabChange: () => void;
}

export const SearchPanel: React.FC<SearchPanelProps> = ({ onClassSelect, onTabChange }) => {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (query.length < 2) {
      setResults([]);
      return;
    }

    setLoading(true);
    invoke<any[]>('search_classes', { query })
      .then(setResults)
      .catch(console.error)
      .finally(() => setLoading(false));
  }, [query]);

  const handleSelectClass = (className: string) => {
    onClassSelect(className);
    onTabChange();
  };

  return (
    <div className="search-panel">
      <div className="search-container">
        <input
          type="text"
          placeholder="Search classes or methods..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          className="search-input"
        />
        {loading && <span className="loading">Loading...</span>}
      </div>

      {results.length > 0 && (
        <div className="search-results">
          {results.map((cls) => (
            <div 
              key={cls.full_name}
              className="search-result-item"
              onClick={() => handleSelectClass(cls.full_name)}
            >
              <div className="result-name">{cls.name}</div>
              <div className="result-path">{cls.package}</div>
              <div className="result-meta">
                {cls.methods.length} methods · {cls.fields.length} fields
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
