// src/components/CallGraphViewer.tsx
import React, { useEffect, useRef, useState } from 'react';
import * as d3 from 'd3';

interface CallGraphViewerProps {
  callGraph: any;
  onMethodSelect: (method: string) => void;
}

export const CallGraphViewer: React.FC<CallGraphViewerProps> = ({ callGraph, onMethodSelect }) => {
  const svgRef = useRef<SVGSVGElement>(null);
  const [selectedNode, setSelectedNode] = useState<string | null>(null);
  const [zoomLevel, setZoomLevel] = useState(1);

  useEffect(() => {
    if (!svgRef.current || !callGraph) return;

    const width = svgRef.current.clientWidth;
    const height = svgRef.current.clientHeight;

    // Prepare data
    const nodes = callGraph.nodes.slice(0, 500); // Limit to prevent performance issues
    const edges = callGraph.edges.filter((e: any) =>
      nodes.some((n: any) => n.id === e.from_id) && nodes.some((n: any) => n.id === e.to_id)
    );

    // Create simulation
    const simulation = d3.forceSimulation(nodes)
      .force('link', d3.forceLink(edges)
        .id((d: any) => d.id)
        .distance(80)
      )
      .force('charge', d3.forceManyBody().strength(-300))
      .force('center', d3.forceCenter(width / 2, height / 2))
      .force('collision', d3.forceCollide(30));

    // Clear previous content
    d3.select(svgRef.current).selectAll("*").remove();

    const svg = d3.select(svgRef.current)
      .attr('width', width)
      .attr('height', height);

    const g = svg.append('g');

    // Draw edges
    const link = g.selectAll('line')
      .data(edges)
      .enter()
      .append('line')
      .attr('stroke', '#ccc')
      .attr('stroke-width', (d: any) => Math.min(d.count / 2, 3))
      .attr('opacity', 0.6);

    // Draw nodes
    const node = g.selectAll('circle')
      .data(nodes)
      .enter()
      .append('circle')
      .attr('r', (d: any) => d.is_entry_point ? 8 : 5)
      .attr('fill', (d: any) => d.is_entry_point ? '#ff6b6b' : '#4ecdc4')
      .attr('stroke', '#fff')
      .attr('stroke-width', 2)
      .attr('cursor', 'pointer')
      .on('click', (e, d: any) => {
        setSelectedNode(d.id);
        onMethodSelect(d.id);
      })
      .call(drag(simulation));

    // Add labels
    const labels = g.selectAll('text')
      .data(nodes)
      .enter()
      .append('text')
      .attr('text-anchor', 'middle')
      .attr('dy', '0.3em')
      .attr('font-size', '10px')
      .attr('pointer-events', 'none')
      .text((d: any) => d.method_name.substring(0, 8));

    // Update positions on tick
    simulation.on('tick', () => {
      link
        .attr('x1', (d: any) => d.source.x)
        .attr('y1', (d: any) => d.source.y)
        .attr('x2', (d: any) => d.target.x)
        .attr('y2', (d: any) => d.target.y);

      node
        .attr('cx', (d: any) => d.x)
        .attr('cy', (d: any) => d.y);

      labels
        .attr('x', (d: any) => d.x)
        .attr('y', (d: any) => d.y);
    });

    // Zoom interaction
    const zoom = d3.zoom<SVGSVGElement, unknown>()
      .on('zoom', (event) => {
        g.attr('transform', event.transform);
        setZoomLevel(event.transform.k);
      });

    svg.call(zoom);

    return () => {
      simulation.stop();
    };
  }, [callGraph]);

  const drag = (simulation: d3.Simulation<any, undefined>) => {
    const dragstarted = (event: any) => {
      if (!event.active) simulation.alphaTarget(0.3).restart();
      event.subject.fx = event.subject.x;
      event.subject.fy = event.subject.y;
    };

    const dragged = (event: any) => {
      event.subject.fx = event.x;
      event.subject.fy = event.y;
    };

    const dragended = (event: any) => {
      if (!event.active) simulation.alphaTarget(0);
      event.subject.fx = null;
      event.subject.fy = null;
    };

    return d3.drag<SVGCircleElement, any>()
      .on('start', dragstarted)
      .on('drag', dragged)
      .on('end', dragended);
  };

  return (
    <div className="call-graph-viewer">
      <div className="graph-controls">
        <span>Zoom: {zoomLevel.toFixed(2)}x</span>
        <button onClick={() => {
          if (svgRef.current) {
            d3.select(svgRef.current).transition().duration(750).call(
              d3.zoom<SVGSVGElement, unknown>().transform,
              d3.zoomIdentity.translate(0, 0).scale(1)
            );
          }
        }}>
          Reset View
        </button>
      </div>
      <svg ref={svgRef} className="graph-canvas"></svg>
    </div>
  );
};
