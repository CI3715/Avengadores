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
  if (!presupuesto) return <span className="texto-explicativo">Sin presupuesto en la consulta</span>;

  const { etiqueta, clase } = presentarEstadoPresupuesto(presupuesto.estado);
  return (
    <div className="informe-gasto-limite">
      <strong className="monto">{mostrarMonto(presupuesto.monto_limite, presupuesto.moneda)}</strong>
      <span className={`insignia presupuesto-estado presupuesto-estado--${clase}`}>{etiqueta}</span>
      {presupuesto.porcentaje !== null && <span>{presupuesto.porcentaje} % consumido</span>}
      <DetalleTasasFaltantes tasas={presupuesto.tasas_faltantes} titulo="Tasas faltantes del presupuesto" />
    </div>
  );
}

export default function DesgloseGastoPorCategoria({ filas, moneda, cuentaFiltrada }: DesgloseProps) {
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
      <div className="informe-gasto-tabla-contenedor" tabIndex={0} role="region" aria-label="Tabla de gastos por categoría">
        <table className="informe-gasto-tabla">
          <thead>
            <tr>
              <th scope="col">Categoría</th>
              <th scope="col">Gasto directo</th>
              <th scope="col">Gasto con subcategorías</th>
              <th scope="col">Presupuesto mensual</th>
            </tr>
          </thead>
          <tbody>
            {ordenadas.map((fila) => (
              <tr key={fila.categoria_id}>
                <th scope="row" className={fila.padre_id ? "informe-gasto-subcategoria" : undefined}>
                  {fila.nombre}
                  {fila.archivada && <span className="insignia insignia--neutra">Archivada</span>}
                  <DetalleTasasFaltantes tasas={fila.tasas_faltantes} />
                </th>
                <td className="monto">{fila.gasto_directo === null ? "No disponible" : mostrarMonto(fila.gasto_directo, moneda)}</td>
                <td className="monto">{fila.gasto_con_subcategorias === null ? "No disponible" : mostrarMonto(fila.gasto_con_subcategorias, moneda)}</td>
                <td><PresupuestoDeLaCategoria presupuesto={fila.presupuesto} /></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
