import { useEffect, useMemo, useRef } from "react";
import * as echarts from "echarts";
import type { SubtotalMonedaDto } from "../../tipos/cuenta";
import type { MonedaDto } from "../../tipos/moneda";
import type { PuntoEvolucionPatrimonioDto } from "../../tipos/patrimonio";
import { formatearFecha } from "../../utilidades/fechas";

interface GraficasPatrimonioProps {
  monedaBase: string;
  subtotales: SubtotalMonedaDto[];
  monedas: MonedaDto[];
  puntosEvolucion: PuntoEvolucionPatrimonioDto[];
}

function leerColorCss(nombreVariable: string, respaldo: string): string {
  if (typeof window === "undefined") return respaldo;
  const valor = getComputedStyle(document.documentElement)
    .getPropertyValue(nombreVariable)
    .trim();
  return valor || respaldo;
}

export function GraficasPatrimonio({
  monedaBase,
  subtotales,
  monedas,
  puntosEvolucion,
}: GraficasPatrimonioProps) {
  const refBarras = useRef<HTMLDivElement | null>(null);
  const refLinea = useRef<HTMLDivElement | null>(null);

  const paleta = useMemo(
    () => [
      leerColorCss("--grafico-1", "#2563eb"),
      leerColorCss("--grafico-2", "#16a34a"),
      leerColorCss("--grafico-3", "#d97706"),
      leerColorCss("--grafico-4", "#9333ea"),
      leerColorCss("--grafico-5", "#dc2626"),
      leerColorCss("--grafico-6", "#0891b2"),
    ],
    []
  );

  // Gráfica 1: Barras de composición por moneda (valores calculados en el núcleo)
  useEffect(() => {
    const el = refBarras.current;
    if (!el || subtotales.length === 0) return;

    const chart = echarts.init(el);

    const etiquetas = subtotales.map((s) => {
      const nombre = monedas.find((m) => m.codigo === s.moneda)?.nombre;
      return nombre ? `${s.moneda} · ${nombre}` : s.moneda;
    });

    const serieDatos = subtotales.map((s, idx) => ({
      value: Number(s.total),
      totalFormateado: s.total_formateado,
      itemStyle: { color: paleta[idx % paleta.length] },
    }));

    chart.setOption({
      tooltip: {
        trigger: "axis",
        axisPointer: { type: "shadow" },
        formatter: (params: unknown) => {
          const item = Array.isArray(params) ? params[0] : params;
          const data = (item as { data?: { totalFormateado?: string }; name?: string })
            ?.data;
          const nombre = (item as { name?: string })?.name ?? "";
          return `${nombre}<br/><strong>${data?.totalFormateado ?? ""}</strong>`;
        },
      },
      grid: { left: 12, right: 16, top: 20, bottom: 28, containLabel: true },
      xAxis: {
        type: "category",
        data: etiquetas,
        axisLabel: { fontSize: 11, interval: 0, overflow: "truncate", width: 85 },
      },
      yAxis: {
        type: "value",
        axisLabel: { fontSize: 11 },
      },
      series: [
        {
          type: "bar",
          data: serieDatos,
          barMaxWidth: 44,
        },
      ],
    });

    const observador = new ResizeObserver(() => chart.resize());
    observador.observe(el);

    return () => {
      observador.disconnect();
      chart.dispose();
    };
  }, [subtotales, monedas, paleta]);

  // Gráfica 2: Línea de evolución mensual al cierre en moneda base
  // Si un mes tiene tasa faltante, no se dibuja como valor numérico válido y se marca explícitamente
  useEffect(() => {
    const el = refLinea.current;
    if (!el || puntosEvolucion.length === 0) return;

    const chart = echarts.init(el);
    const colorLinea = leerColorCss("--color-marca", "#0f766e");
    const colorAlerta = leerColorCss("--color-advertencia", "#d9a21b");

    const meses = puntosEvolucion.map((p) => p.anio_mes);
    const valoresSerie = puntosEvolucion.map((p) => {
      if (p.tasa_faltante || p.patrimonio_moneda_base == null) {
        return {
          value: null,
          tasaFaltante: true,
          aviso: p.tasa_faltante_aviso ?? "Falta tasa de cambio para este mes",
          fechaCierre: p.fecha_cierre,
        };
      }
      return {
        value: Number(p.patrimonio_moneda_base),
        tasaFaltante: false,
        formateado: p.patrimonio_formateado ?? p.patrimonio_moneda_base,
        fechaCierre: p.fecha_cierre,
      };
    });

    const puntosSinTasa = puntosEvolucion
      .map((p, idx) =>
        p.tasa_faltante || p.patrimonio_moneda_base == null
          ? {
              name: "Sin tasa",
              coord: [idx, 0],
              value: "!",
              aviso: p.tasa_faltante_aviso ?? "Tasa faltante",
            }
          : null
      )
      .filter((x): x is NonNullable<typeof x> => x !== null);

    chart.setOption({
      tooltip: {
        trigger: "axis",
        formatter: (params: unknown) => {
          const item = Array.isArray(params) ? params[0] : params;
          const idx = (item as { dataIndex?: number })?.dataIndex ?? 0;
          const punto = puntosEvolucion[idx];
          if (!punto) return "";
          const fechaLocal = formatearFecha(punto.fecha_cierre);
          if (punto.tasa_faltante || punto.patrimonio_moneda_base == null) {
            return `${punto.anio_mes} (cierre ${fechaLocal})<br/><strong>${
              punto.tasa_faltante_aviso ?? "Tasa faltante — no se calcula"
            }</strong>`;
          }
          return `${punto.anio_mes} (cierre ${fechaLocal})<br/><strong>${
            punto.patrimonio_formateado ?? punto.patrimonio_moneda_base
          }</strong>`;
        },
      },
      grid: { left: 12, right: 16, top: 24, bottom: 28, containLabel: true },
      xAxis: {
        type: "category",
        data: meses,
        axisLabel: { fontSize: 11 },
      },
      yAxis: {
        type: "value",
        scale: true,
        axisLabel: { fontSize: 11 },
      },
      series: [
        {
          name: `Patrimonio (${monedaBase})`,
          type: "line",
          data: valoresSerie,
          connectNulls: false,
          smooth: false,
          lineStyle: { color: colorLinea, width: 2 },
          itemStyle: { color: colorLinea },
          markPoint:
            puntosSinTasa.length > 0
              ? {
                  symbol: "diamond",
                  symbolSize: 14,
                  itemStyle: { color: colorAlerta },
                  label: { color: "#111827", fontSize: 10 },
                  data: puntosSinTasa,
                }
              : undefined,
        },
      ],
    });

    const observador = new ResizeObserver(() => chart.resize());
    observador.observe(el);

    return () => {
      observador.disconnect();
      chart.dispose();
    };
  }, [puntosEvolucion, monedaBase]);

  const mesesConTasaFaltante = puntosEvolucion.filter((p) => p.tasa_faltante);

  return (
    <div className="patrimonio-graficas-grid">
      <section className="tarjeta patrimonio-tarjeta">
        <header className="tarjeta-encabezado">
          <div>
            <h2 className="tarjeta-encabezado-titulo">Composición por moneda</h2>
            <p className="tarjeta-encabezado-subtitulo">
              Valores calculados por el núcleo; pasa el cursor o toca para ver el detalle
            </p>
          </div>
        </header>
        <div
          ref={refBarras}
          className="patrimonio-echarts-lienzo"
          aria-label="Gráfica de barras de composición del patrimonio"
        />
      </section>

      <section className="tarjeta patrimonio-tarjeta">
        <header className="tarjeta-encabezado">
          <div>
            <h2 className="tarjeta-encabezado-titulo">
              Evolución mensual al cierre ({monedaBase})
            </h2>
            <p className="tarjeta-encabezado-subtitulo">
              Patrimonio al cierre de cada mes en moneda base
            </p>
          </div>
        </header>
        <div
          ref={refLinea}
          className="patrimonio-echarts-lienzo"
          aria-label="Gráfica de línea de evolución mensual del patrimonio"
        />

        {mesesConTasaFaltante.length > 0 && (
          <ul className="patrimonio-faltantes-lista">
            {mesesConTasaFaltante.map((m) => (
              <li key={m.anio_mes}>
                <strong>{m.anio_mes}</strong> ({formatearFecha(m.fecha_cierre)}):{" "}
                {m.tasa_faltante_aviso ?? "Falta tasa de cambio para este cierre"}.
              </li>
            ))}
          </ul>
        )}

        {puntosEvolucion.length > 0 && (
          <div className="patrimonio-evolucion-tabla-wrap">
            <table className="patrimonio-evolucion-tabla">
              <thead>
                <tr>
                  <th>Mes</th>
                  <th>Cierre</th>
                  <th className="columna-derecha">Patrimonio ({monedaBase})</th>
                </tr>
              </thead>
              <tbody>
                {puntosEvolucion.map((punto) => (
                  <tr key={punto.anio_mes}>
                    <td>{punto.anio_mes}</td>
                    <td>{formatearFecha(punto.fecha_cierre)}</td>
                    <td className="columna-derecha">
                      {punto.tasa_faltante || !punto.patrimonio_formateado ? (
                        <span>
                          Sin tasa —{" "}
                          {punto.tasa_faltante_aviso ?? "Tasa faltante"}
                        </span>
                      ) : (
                        <strong>{punto.patrimonio_formateado}</strong>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
