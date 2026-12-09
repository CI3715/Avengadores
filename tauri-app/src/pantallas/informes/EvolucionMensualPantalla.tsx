import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import { useInformeMensual } from "../../hooks/useInformeMensual";
import { consultarEvolucionMensual } from "../../servicios/informesPatrimonioServicio";
import type { EvolucionMensualDto } from "../../tipos/patrimonio";
import { mostrarMes, mostrarMesCorto, mostrarMonto } from "../presupuestos/presentacionPresupuesto";
import FiltrosInformeMensual from "./FiltrosInformeMensual";
import GraficoInforme, { colorGrafico, valorGrafico } from "./GraficoInforme";

function ImporteMensual({ monto, formateado, moneda }: { monto: string | null; formateado?: string; moneda: string }) {
  if (monto === null) return <span className="texto-explicativo">No disponible</span>;
  return <span className="monto">{formateado ?? mostrarMonto(monto, moneda)}</span>;
}

function DetalleMensual({ informe }: { informe: EvolucionMensualDto }) {
  const { moneda_base: moneda, meses } = informe;
  return (
    <>
      <GraficoInforme etiqueta={`Ingresos y gastos mensuales en ${moneda}`} opciones={{
        color: [colorGrafico("--color-marca"), colorGrafico("--color-advertencia")],
        legend: { top: 0, data: ["Ingresos", "Gastos"] },
        grid: { left: 64, right: 20, top: 40, bottom: 42 },
        xAxis: {
          type: "category",
          data: meses.map((mes) => mes.mes),
          axisLabel: { interval: 0, hideOverlap: true, formatter: mostrarMesCorto },
        },
        yAxis: [{ type: "value" }, { type: "value", min: 0, max: 1, show: false }],
        tooltip: {
          trigger: "item",
          confine: true,
          formatter: (datos) => {
            const item = Array.isArray(datos) ? datos[0] : datos;
            const mes = item && meses[item.dataIndex];
            if (!item || !mes) return "";
            const aviso = document.createElement("div");
            if (item.seriesType === "bar") {
              const ingreso = item.seriesIndex === 0;
              const monto = ingreso ? mes.ingresos : mes.gastos;
              if (monto === null) return "";
              const formateado = ingreso ? mes.ingresos_formateado : mes.gastos_formateado;
              aviso.textContent = `${ingreso ? "Ingreso" : "Gasto"}: ${formateado ?? mostrarMonto(monto, moneda)}`;
              return aviso;
            }

            if (!mes.tasas_faltantes.length) return "";
            const titulo = document.createElement("strong");
            titulo.textContent = mostrarMesCorto(mes.mes);
            aviso.append(titulo);
            for (const tasa of mes.tasas_faltantes) {
              const linea = document.createElement("div");
              linea.textContent = `Falta la tasa ${tasa}`;
              aviso.append(linea);
            }
            return aviso;
          },
        },
        series: [
          { name: "Ingresos", type: "bar", barMaxWidth: 28, data: meses.map((mes) => valorGrafico(mes.ingresos)) },
          { name: "Gastos", type: "bar", barMaxWidth: 28, data: meses.map((mes) => valorGrafico(mes.gastos)) },
          {
            // El indicador está en un eje propio y no representa un monto.
            type: "scatter", yAxisIndex: 1, symbol: "diamond", symbolSize: 17,
            itemStyle: { color: colorGrafico("--color-advertencia-texto") },
            label: { show: true, position: "inside", formatter: "!", color: "#fff" },
            data: meses.map((mes) => [mes.mes, mes.tasas_faltantes.length ? 0.08 : "-"]),
          },
        ],
      }} />
      <div className="informe-gasto-tabla-contenedor informe-tabla-distribuida" tabIndex={0} role="region" aria-label="Tabla de evolución mensual">
        <table className="informe-gasto-tabla informe-tabla-mensual">
          <colgroup>
            <col />
            <col />
            <col />
            <col />
            <col className="informe-col-notas" />
          </colgroup>
          <thead>
            <tr>
              <th scope="col">Mes</th>
              <th scope="col">Ingresos</th>
              <th scope="col">Gastos</th>
              <th scope="col">Neto</th>
              <th scope="col">Notas</th>
            </tr>
          </thead>
          <tbody>
            {meses.map((mes) => (
              <tr key={mes.mes}>
                <th scope="row">{mostrarMes(mes.mes)}</th>
                <td><ImporteMensual monto={mes.ingresos} formateado={mes.ingresos_formateado} moneda={moneda} /></td>
                <td><ImporteMensual monto={mes.gastos} formateado={mes.gastos_formateado} moneda={moneda} /></td>
                <td><ImporteMensual monto={mes.resultado_neto} formateado={mes.resultado_neto_formateado} moneda={moneda} /></td>
                <td className="informe-nota">
                  {mes.tasas_faltantes.length > 0
                    ? `Tasas faltantes: ${mes.tasas_faltantes.join(", ")}`
                    : <span aria-label="Sin notas">—</span>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

export default function EvolucionMensualPantalla() {
  const { informe, filtros, rangoResuelto, setFiltros, cargando, error, recargar } = useInformeMensual(consultarEvolucionMensual);

  return (
    <>
      <CabeceraPagina titulo="Evolución mensual" subtitulo="Consulta tus ingresos, gastos y resultado neto por mes." />
      <div className="page-contenido">
        <section className="tarjeta informe-gasto-desglose informe-bloque" aria-labelledby="evolucion-mensual-titulo">
          <h2 id="evolucion-mensual-titulo" className="tarjeta-encabezado-titulo">
            Ingresos y gastos{informe ? ` (${informe.moneda_base})` : ""}
          </h2>
          <FiltrosInformeMensual id="evolucion-mensual" filtros={filtros} rangoResuelto={rangoResuelto} onConsultar={setFiltros} integrado />
          {cargando && <p role="status" className="texto-explicativo">Cargando evolución mensual…</p>}
          {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
          {informe && !informe.hay_datos && <EstadoVacio titulo="No hay movimientos en este rango" />}
          {informe?.hay_datos && <DetalleMensual informe={informe} />}
        </section>
      </div>
    </>
  );
}
