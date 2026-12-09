import { useEffect, useRef } from "react";
import { init, use } from "echarts/core";
import { BarChart, LineChart, ScatterChart } from "echarts/charts";
import { GridComponent, LegendComponent, TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import type { EChartsOption } from "echarts";
import "./gastoPorCategoria.css";

use([BarChart, LineChart, ScatterChart, GridComponent, LegendComponent, TooltipComponent, CanvasRenderer]);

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
  puntosTeclado?: { serie: number; texto: string }[];
}

export default function GraficoInforme({ etiqueta, opciones, onSeleccionar, puntosTeclado }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const lectura = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    const lienzo = ref.current;
    if (!lienzo) return;
    const grafico = init(lienzo);
    grafico.setOption({ animation: false, ...opciones });
    grafico.on("click", "series", (evento) => onSeleccionar?.(evento.dataIndex));
    const resumen = lectura.current;
    const puntos = puntosTeclado ?? [];
    let indice = 0;
    function leerPunto() {
      const punto = puntos[indice];
      if (!punto) return;
      grafico.dispatchAction({ type: "showTip", seriesIndex: punto.serie, dataIndex: indice });
      if (resumen) resumen.textContent = punto.texto;
    }
    function iniciarLectura() {
      if (lienzo?.matches(":focus-visible")) leerPunto();
    }
    function moverPunto(evento: KeyboardEvent) {
      switch (evento.key) {
        case "ArrowLeft": indice = Math.max(0, indice - 1); break;
        case "ArrowRight": indice = Math.min(puntos.length - 1, indice + 1); break;
        case "Home": indice = 0; break;
        case "End": indice = puntos.length - 1; break;
        default: return;
      }
      evento.preventDefault();
      leerPunto();
    }
    function cerrarDetalle() {
      grafico.dispatchAction({ type: "hideTip" });
      if (resumen) resumen.textContent = "";
    }

    if (puntos.length) {
      lienzo.addEventListener("focus", iniciarLectura);
      lienzo.addEventListener("keydown", moverPunto);
      lienzo.addEventListener("blur", cerrarDetalle);
    }
    const observador = new ResizeObserver(() => grafico.resize());
    observador.observe(lienzo);
    return () => {
      observador.disconnect();
      lienzo.removeEventListener("focus", iniciarLectura);
      lienzo.removeEventListener("keydown", moverPunto);
      lienzo.removeEventListener("blur", cerrarDetalle);
      grafico.dispose();
    };
  }, [opciones, onSeleccionar, puntosTeclado]);

  const conTeclado = Boolean(puntosTeclado?.length);
  return (
    <>
      <div
        ref={ref}
        className="informe-grafico"
        role="img"
        aria-label={conTeclado ? `${etiqueta}. Usa las flechas para consultar cada mes.` : etiqueta}
        tabIndex={conTeclado ? 0 : undefined}
      />
      {conTeclado && <span ref={lectura} role="status" className="informe-grafico-lectura" />}
    </>
  );
}
