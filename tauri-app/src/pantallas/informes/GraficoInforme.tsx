import { useEffect, useRef } from "react";
import { init, use } from "echarts/core";
import { BarChart, LineChart } from "echarts/charts";
import { GridComponent, LegendComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import type { EChartsOption } from "echarts";
import "./gastoPorCategoria.css";

use([BarChart, LineChart, GridComponent, LegendComponent, CanvasRenderer]);

// ECharts solo recibe una aproximación para dibujar. Las tablas conservan el decimal de Rust.
export function valorGrafico(monto: string | null) {
  return monto === null ? "-" : Number(monto);
}

export function colorGrafico(variable: string) {
  return getComputedStyle(document.documentElement).getPropertyValue(variable).trim();
}

interface Props {
  etiqueta: string;
  opciones: EChartsOption;
  onSeleccionar?: (indice: number) => void;
}

export default function GraficoInforme({ etiqueta, opciones, onSeleccionar }: Props) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const lienzo = ref.current;
    if (!lienzo) return;
    const grafico = init(lienzo);
    grafico.setOption({ animation: false, ...opciones });
    grafico.on("click", "series", (evento) => onSeleccionar?.(evento.dataIndex));
    const observador = new ResizeObserver(() => grafico.resize());
    observador.observe(lienzo);
    return () => {
      observador.disconnect();
      grafico.dispose();
    };
  }, [opciones, onSeleccionar]);

  return <div ref={ref} className="informe-grafico" role="img" aria-label={etiqueta} />;
}
