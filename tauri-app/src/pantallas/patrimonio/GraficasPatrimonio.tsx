import { useState } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import FiltroOpciones from "../../componentes/comunes/FiltroOpciones";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useEvolucionPatrimonio } from "../../hooks/usePatrimonio";
import type { SubtotalMonedaDto } from "../../tipos/cuenta";
import type { MonedaDto } from "../../tipos/moneda";
import type { CuentaPatrimonioDto, EvolucionPatrimonioDto, PuntoEvolucionPatrimonioDto } from "../../tipos/patrimonio";
import { formatearFecha } from "../../utilidades/fechas";
import FiltrosInformeMensual from "../informes/FiltrosInformeMensual";
import GraficoInforme, { colorGrafico, valorGrafico } from "../informes/GraficoInforme";
import { mostrarMonto } from "../presupuestos/presentacionPresupuesto";
import ComposicionMoneda from "./ComposicionMoneda";

const VISTAS_COMPOSICION = [
  { valor: "cuenta", etiqueta: "Por cuenta" },
  { valor: "moneda", etiqueta: "Por moneda" },
];

interface ComposicionPatrimonioProps {
  cuentas: CuentaPatrimonioDto[];
  monedaBase: string;
  subtotales: SubtotalMonedaDto[];
  monedas: MonedaDto[];
}

export function ComposicionPatrimonio({ cuentas, monedaBase, subtotales, monedas }: ComposicionPatrimonioProps) {
  const [vista, setVista] = useState("cuenta");

  return (
    <section className="tarjeta patrimonio-tarjeta patrimonio-composicion-grafico" aria-labelledby="patrimonio-composicion">
      <header className="patrimonio-composicion-cabecera">
        <h2 id="patrimonio-composicion" className="tarjeta-encabezado-titulo">Composición</h2>
        <FiltroOpciones
          opciones={VISTAS_COMPOSICION}
          valor={vista}
          onCambiar={setVista}
          etiquetaAccesible="Vista de composición"
        />
      </header>
      {vista === "cuenta"
        ? <BarrasPorCuenta key={monedaBase} cuentas={cuentas} monedaBase={monedaBase} />
        : <div className="patrimonio-resumen-lista" tabIndex={0} role="region" aria-label="Subtotales por moneda">
          <ComposicionMoneda subtotales={subtotales} monedas={monedas} />
        </div>}
    </section>
  );
}

function BarrasPorCuenta({ cuentas, monedaBase }: { cuentas: CuentaPatrimonioDto[]; monedaBase: string }) {
  const [preferencia, setPreferencia] = useState("");
  const monedas = [...new Set(cuentas.map((cuenta) => cuenta.moneda))];
  const moneda = monedas.includes(preferencia) ? preferencia : monedas.includes(monedaBase) ? monedaBase : monedas[0];
  const comparables = cuentas.filter((cuenta) => cuenta.moneda === moneda);

  return (
    <div className="patrimonio-barras-cuentas">
      <div className="patrimonio-composicion-moneda">
        {monedas.length > 1 ? (
          <CampoFormulario etiqueta="Moneda de las cuentas" htmlFor="composicion-moneda">
            <select id="composicion-moneda" value={moneda} onChange={(evento) => setPreferencia(evento.target.value)}>
              {monedas.map((codigo) => <option key={codigo}>{codigo}</option>)}
            </select>
          </CampoFormulario>
        ) : (
          <p className="texto-explicativo">Saldos en {moneda}</p>
        )}
      </div>
      <GraficoInforme etiqueta={`Saldos de cuentas en ${moneda}`} opciones={{
        color: ["#477fb5"],
        grid: { left: 54, right: 20, top: 12, bottom: 32 },
        xAxis: {
          type: "category",
          data: comparables.map((cuenta) => cuenta.nombre),
          axisLabel: { overflow: "truncate", width: 85, hideOverlap: true },
        },
        yAxis: { type: "value", splitNumber: 3 },
        series: [{ type: "bar", barMaxWidth: 40, data: comparables.map((cuenta) => valorGrafico(cuenta.saldo)) }],
      }} />
    </div>
  );
}

export function GraficasPatrimonio() {
  const { informe, error, cargando, filtros, rangoResuelto, setFiltros, recargar } = useEvolucionPatrimonio();

  return (
    <section className="tarjeta informe-gasto-desglose informe-bloque" aria-labelledby="patrimonio-evolucion-titulo">
      <h2 id="patrimonio-evolucion-titulo" className="tarjeta-encabezado-titulo">Patrimonio al cierre de cada mes</h2>
      <FiltrosInformeMensual id="patrimonio-evolucion" filtros={filtros} rangoResuelto={rangoResuelto} onConsultar={setFiltros} integrado periodosRapidos />
      {cargando && <p role="status" className="texto-explicativo">Cargando evolución del patrimonio…</p>}
      {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
      {informe && !informe.hay_datos && <EstadoVacio titulo="No hay saldos en este rango" />}
      {informe?.hay_datos && <GraficaCierres informe={informe} />}
    </section>
  );
}

const formatoMesCorto = new Intl.DateTimeFormat("es-VE", { month: "short", year: "numeric", timeZone: "UTC" });

function mesCorto(mes: string) {
  const partes = formatoMesCorto.formatToParts(new Date(`${mes}-01T00:00:00Z`));
  const nombre = partes.find((parte) => parte.type === "month")?.value.replace(/\.$/, "");
  const anio = partes.find((parte) => parte.type === "year")?.value;
  return nombre && anio ? `${nombre[0].toUpperCase()}${nombre.slice(1)} ${anio}` : mes;
}

function importeDelCierre(punto: PuntoEvolucionPatrimonioDto, moneda: string) {
  if (punto.patrimonio_total === null) return punto.tasas_faltantes.length ? "No disponible" : "Sin saldo";
  return punto.patrimonio_formateado ?? mostrarMonto(punto.patrimonio_total, moneda);
}

function GraficaCierres({ informe }: { informe: EvolucionPatrimonioDto }) {
  const { moneda_base: moneda, puntos } = informe;
  const detalles = puntos.map((punto) => [
    mesCorto(punto.mes),
    `Cierre: ${formatearFecha(punto.fecha_cierre)}`,
    `Patrimonio: ${importeDelCierre(punto, moneda)}`,
    ...punto.tasas_faltantes.map((tasa) => `Falta la tasa ${tasa}`),
  ]);

  return (
    <GraficoInforme
      etiqueta={`Patrimonio al cierre en ${moneda}`}
      puntosTeclado={puntos.map((punto, indice) => ({
        serie: punto.tasas_faltantes.length ? 1 : 0,
        texto: detalles[indice].join(". "),
      }))}
      opciones={{
        color: [colorGrafico("--color-marca")],
        grid: { left: 64, right: 20, top: 20, bottom: 42 },
        xAxis: {
          type: "category", data: puntos.map((punto) => punto.mes),
          axisLabel: { interval: 0, hideOverlap: true, formatter: mesCorto },
        },
        yAxis: [{ type: "value", scale: true }, { type: "value", min: 0, max: 1, show: false }],
        tooltip: {
          trigger: "axis",
          triggerOn: "mousemove|click|mousewheel",
          confine: true,
          formatter: (datos) => {
            const item = Array.isArray(datos) ? datos[0] : datos;
            const lineas = item && detalles[item.dataIndex];
            if (!lineas) return "";
            const detalle = document.createElement("div");
            lineas.forEach((texto, indice) => {
              const linea = document.createElement(indice === 0 ? "strong" : "div");
              linea.textContent = texto;
              detalle.append(linea);
            });
            return detalle;
          },
        },
        series: [
          {
            type: "line", connectNulls: false, smooth: false, showSymbol: true, symbolSize: 7,
            data: puntos.map((punto) => valorGrafico(punto.patrimonio_total)),
          },
          {
            // Eje independiente: el aviso no es un monto ni un punto de la serie de patrimonio.
            type: "scatter", yAxisIndex: 1, symbol: "diamond", symbolSize: 17,
            itemStyle: { color: colorGrafico("--color-advertencia-texto") },
            label: { show: true, position: "inside", formatter: "!", color: "#fff" },
            data: puntos.map((punto) => [punto.mes, punto.tasas_faltantes.length ? 0.08 : "-"]),
          },
        ],
      }} />
  );
}
