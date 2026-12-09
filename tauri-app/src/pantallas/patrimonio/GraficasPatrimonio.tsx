import { useState } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useEvolucionPatrimonio } from "../../hooks/usePatrimonio";
import type { CuentaPatrimonioDto } from "../../tipos/patrimonio";
import { formatearFecha } from "../../utilidades/fechas";
import FiltrosInformeMensual from "../informes/FiltrosInformeMensual";
import GraficoInforme, { colorGrafico, valorGrafico } from "../informes/GraficoInforme";
import { DetalleTasasFaltantes } from "../informes/DesgloseGastoPorCategoria";
import { mostrarMes, mostrarMonto } from "../presupuestos/presentacionPresupuesto";

export function ComposicionPatrimonio({ cuentas, monedaBase }: { cuentas: CuentaPatrimonioDto[]; monedaBase: string }) {
  const [preferencia, setPreferencia] = useState("");
  const monedas = [...new Set(cuentas.map((cuenta) => cuenta.moneda))];
  const moneda = monedas.includes(preferencia) ? preferencia : monedas.includes(monedaBase) ? monedaBase : monedas[0];
  const comparables = cuentas.filter((cuenta) => cuenta.moneda === moneda);

  return (
    <section className="tarjeta informe-gasto-desglose" aria-labelledby="composicion-cuentas">
      <h2 id="composicion-cuentas" className="tarjeta-encabezado-titulo">Composición por cuenta</h2>
      <CampoFormulario etiqueta="Moneda de las cuentas" htmlFor="composicion-moneda">
        <select id="composicion-moneda" value={moneda} onChange={(evento) => setPreferencia(evento.target.value)}>
          {monedas.map((codigo) => <option key={codigo}>{codigo}</option>)}
        </select>
      </CampoFormulario>
      <GraficoInforme etiqueta={`Saldos de cuentas en ${moneda}`} opciones={{
        color: [colorGrafico("--color-marca")],
        grid: { left: 64, right: 20, top: 20, bottom: 48 },
        xAxis: { type: "category", data: comparables.map((cuenta) => cuenta.nombre), axisLabel: { overflow: "truncate", width: 85 } },
        yAxis: { type: "value" },
        series: [{ type: "bar", barMaxWidth: 44, data: comparables.map((cuenta) => valorGrafico(cuenta.saldo)) }],
      }} />
      <p className="texto-explicativo">Consulta los saldos exactos en Detalle por cuenta.</p>
    </section>
  );
}

export function GraficasPatrimonio() {
  const { informe, error, cargando, filtros, rangoResuelto, setFiltros, recargar } = useEvolucionPatrimonio();

  return (
    <section className="informe-bloque" aria-labelledby="patrimonio-evolucion-titulo">
      <h2 id="patrimonio-evolucion-titulo" className="tarjeta-encabezado-titulo">Evolución mensual del patrimonio</h2>
      <FiltrosInformeMensual id="patrimonio-evolucion" filtros={filtros} rangoResuelto={rangoResuelto} onConsultar={setFiltros} />
      {cargando && <p role="status" className="texto-explicativo">Cargando evolución del patrimonio…</p>}
      {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
      {informe && !informe.hay_datos && <section className="tarjeta"><EstadoVacio titulo="No hay saldos en este rango" /></section>}
      {informe?.hay_datos && (
        <section className="tarjeta informe-gasto-desglose">
          <GraficoInforme etiqueta={`Patrimonio al cierre en ${informe.moneda_base}`} opciones={{
            color: [colorGrafico("--color-marca")],
            grid: { left: 64, right: 20, top: 20, bottom: 42 },
            xAxis: { type: "category", data: informe.puntos.map((punto) => mostrarMes(punto.mes)), axisLabel: { hideOverlap: true } },
            yAxis: { type: "value", scale: true },
            series: [{
              type: "line", connectNulls: false, smooth: false,
              data: informe.puntos.map((punto) => valorGrafico(punto.patrimonio_total)),
            }],
          }} />
          <div className="informe-gasto-tabla-contenedor" tabIndex={0} role="region" aria-label="Tabla de evolución del patrimonio">
            <table className="informe-gasto-tabla">
              <thead><tr><th scope="col">Mes</th><th scope="col">Fecha de cierre</th><th scope="col">Patrimonio ({informe.moneda_base})</th></tr></thead>
              <tbody>
                {informe.puntos.map((punto) => (
                  <tr key={punto.mes}>
                    <th scope="row">{mostrarMes(punto.mes)}</th>
                    <td>{formatearFecha(punto.fecha_cierre)}</td>
                    <td className="monto">
                      {punto.patrimonio_total === null
                        ? (punto.tasas_faltantes.length ? "No disponible" : "Sin saldo")
                        : (punto.patrimonio_formateado ?? mostrarMonto(punto.patrimonio_total, informe.moneda_base))}
                      <DetalleTasasFaltantes tasas={punto.tasas_faltantes} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </section>
  );
}
