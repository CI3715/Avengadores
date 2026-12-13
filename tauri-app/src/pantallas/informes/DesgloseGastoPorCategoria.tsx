import { useState } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import GraficoInforme, { colorGrafico, valorGrafico } from "./GraficoInforme";
import type { FilaGastoPorCategoria, PresupuestoMesResumen } from "../../tipos/sugerenciasTipos";
import { mostrarMonto, presentarEstadoPresupuesto } from "../presupuestos/presentacionPresupuesto";

interface DesgloseProps {
  filas: FilaGastoPorCategoria[];
  moneda: string;
  cuentaFiltrada: boolean;
}

export function DetalleTasasFaltantes({ tasas, titulo = "Tasas faltantes" }: { tasas: string[]; titulo?: string }) {
  if (tasas.length === 0) return null;

  return (
    <div className="informe-gasto-tasas">
      <strong>{titulo}</strong>
      <ul>{tasas.map((tasa) => <li key={tasa}>{tasa}</li>)}</ul>
    </div>
  );
}

function PresupuestoDeLaCategoria({ presupuesto }: { presupuesto: PresupuestoMesResumen | null }) {
  if (!presupuesto) return <span className="texto-explicativo">Sin límite</span>;

  const { etiqueta, clase } = presentarEstadoPresupuesto(presupuesto.estado);
  return (
    <>
      <div className="informe-gasto-limite">
        <strong className="monto">{mostrarMonto(presupuesto.monto_limite, presupuesto.moneda, presupuesto.monto_limite_formateado)}</strong>
        <span className={`insignia presupuesto-estado presupuesto-estado--${clase}`}>
          {etiqueta}{presupuesto.porcentaje !== null && ` · ${presupuesto.porcentaje} %`}
        </span>
      </div>
      <DetalleTasasFaltantes tasas={presupuesto.tasas_faltantes} titulo="Tasas faltantes del presupuesto" />
    </>
  );
}

export default function DesgloseGastoPorCategoria({ filas, moneda, cuentaFiltrada }: DesgloseProps) {
  const [categoriaElegida, setCategoriaElegida] = useState("");
  const ids = new Set(filas.map((fila) => fila.categoria_id));
  const raices: FilaGastoPorCategoria[] = [];
  const hijas = new Map<string, FilaGastoPorCategoria[]>();
  for (const fila of filas) {
    const padre = fila.padre_id;
    if (padre && ids.has(padre)) {
      const grupo = hijas.get(padre) ?? [];
      grupo.push(fila);
      hijas.set(padre, grupo);
    } else {
      raices.push(fila);
    }
  }
  const ordenadas = raices.flatMap((raiz) => [raiz, ...(hijas.get(raiz.categoria_id) ?? [])]);

  const seleccionada = ordenadas.find((fila) => fila.categoria_id === categoriaElegida);
  const enTabla = seleccionada
    ? [seleccionada, ...(hijas.get(seleccionada.categoria_id) ?? [])]
    : ordenadas;
  const enGrafico = seleccionada ? enTabla : raices;
  const limites = enGrafico.map((fila) => fila.presupuesto?.moneda === moneda ? fila.presupuesto.monto_limite : null);
  const mostrarLimites = limites.some((limite) => limite !== null);

  return (
    <section className="tarjeta informe-gasto-desglose" aria-labelledby="informe-gasto-desglose">
      <header className="tarjeta-encabezado">
        <div>
          <h2 id="informe-gasto-desglose" className="tarjeta-encabezado-titulo">Desglose por categoría</h2>
          {cuentaFiltrada && (
            <p className="texto-explicativo">Los gastos corresponden a la cuenta elegida. Los presupuestos son globales para el mes.</p>
          )}
        </div>
      </header>
      {enGrafico.length > 0 && <GraficoInforme
        etiqueta={`Gasto acumulado por categoría en ${moneda}`}
        onSeleccionar={(indice) => setCategoriaElegida(enGrafico[indice]?.categoria_id ?? "")}
        opciones={{
          color: [colorGrafico("--color-marca")],
          legend: mostrarLimites ? { top: 0 } : undefined,
          grid: { left: 64, right: 20, top: mostrarLimites ? 40 : 20, bottom: 46 },
          xAxis: { type: "category", data: enGrafico.map((fila) => fila.nombre), axisLabel: { hideOverlap: true, overflow: "truncate", width: 85 } },
          yAxis: { type: "value" },
          tooltip: {
            trigger: "item",
            confine: true,
            formatter: (datos) => {
              const item = Array.isArray(datos) ? datos[0] : datos;
              if (!item) return "";
              const esLimite = item.seriesType === "scatter";
              const fila = enGrafico[item.dataIndex];
              const monto = esLimite ? limites[item.dataIndex] : fila?.gasto_con_subcategorias;
              if (monto == null) return "";
              const formateado = esLimite ? fila?.presupuesto?.monto_limite_formateado : fila?.gasto_con_subcategorias_formateado;
              const detalle = document.createElement("div");
              detalle.textContent = `${esLimite ? "Límite mensual" : "Gasto"}: ${mostrarMonto(monto, moneda, formateado)}`;
              return detalle;
            },
          },
          series: [
            {
              name: "Gasto",
              type: "bar",
              barMaxWidth: 44,
              data: enGrafico.map((fila) => ({
                value: valorGrafico(fila.gasto_con_subcategorias),
                itemStyle: seleccionada?.categoria_id === fila.categoria_id
                  ? { color: colorGrafico("--color-advertencia") } : undefined,
              })),
            },
            {
              name: "Límite mensual",
              type: "scatter",
              symbol: "rect",
              symbolSize: [20, 5],
              itemStyle: { color: colorGrafico("--color-advertencia-texto") },
              data: limites.map((limite, indice) => [indice, valorGrafico(limite)]),
            },
          ],
        }}
      />}
      <div className="informe-filtro-categoria">
        <CampoFormulario etiqueta="Categoría para el desglose" htmlFor="informe-gasto-categoria">
          <select id="informe-gasto-categoria" value={seleccionada?.categoria_id ?? ""} onChange={(evento) => setCategoriaElegida(evento.target.value)}>
            <option value="">Todas las categorías</option>
            {ordenadas.map((fila) => (
              <option key={fila.categoria_id} value={fila.categoria_id}>
                {fila.padre_id ? `${filas.find((padre) => padre.categoria_id === fila.padre_id)?.nombre ?? "Subcategoría"} / ` : ""}
                {fila.nombre}{fila.archivada ? " (archivada)" : ""}
              </option>
            ))}
          </select>
        </CampoFormulario>
      </div>
      <div className="informe-gasto-tabla-contenedor informe-tabla-distribuida" tabIndex={0} role="region" aria-label="Tabla de gastos por categoría">
        <table className="informe-gasto-tabla informe-tabla-categorias">
          <colgroup>
            <col />
            <col />
            <col />
            <col className="informe-col-limite" />
          </colgroup>
          <thead>
            <tr>
              <th scope="col">Categoría</th>
              <th scope="col">Gasto directo</th>
              <th scope="col">Gasto con subcategorías</th>
              <th scope="col">Presupuesto mensual</th>
            </tr>
          </thead>
          <tbody>
            {enTabla.map((fila) => (
              <tr key={fila.categoria_id}>
                <th scope="row" className={fila.padre_id ? "informe-gasto-subcategoria" : undefined}>
                  {fila.padre_id && <span className="informe-gasto-marca-subcategoria" aria-hidden="true">↳ </span>}
                  {fila.nombre}
                  {fila.archivada && <span className="insignia insignia--neutra">Archivada</span>}
                  <DetalleTasasFaltantes tasas={fila.tasas_faltantes} />
                </th>
                <td className="monto">{fila.gasto_directo === null ? "No disponible" : mostrarMonto(fila.gasto_directo, moneda, fila.gasto_directo_formateado)}</td>
                <td className="monto">
                  {fila.gasto_con_subcategorias === null ? "No disponible"
                    : mostrarMonto(fila.gasto_con_subcategorias, moneda, fila.gasto_con_subcategorias_formateado)}
                </td>
                <td><PresupuestoDeLaCategoria presupuesto={fila.presupuesto} /></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
