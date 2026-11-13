// ActividadReciente.tsx — Tarjeta "Actividad reciente" de Mis cuentas: los últimos gastos e ingresos de todas las cuentas.
// Cada fila muestra la categoría (con la marca "Corregido" si tiene ajustes), la nota, la fecha, la cuenta y el monto con signo.
// Al tocar una fila se abre el detalle de su cuenta. Los montos llegan ya formateados por el núcleo; aquí solo se les pone + o −.
import Icono from "../../componentes/comunes/Icono";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import { formatearFecha } from "../../utilidades/fechas";
import type { MovimientoReciente } from "../../hooks/useActividadReciente";
import type { ErrorApp } from "../../tipos/errores";

interface ActividadRecienteProps {
  movimientos: MovimientoReciente[];
  cargando: boolean;
  error: ErrorApp | null;
  onAbrirCuenta: (cuentaId: string) => void; // abre el detalle de la cuenta del movimiento
}

function ActividadReciente({ movimientos, cargando, error, onAbrirCuenta }: ActividadRecienteProps) {
  return (
    <section className="tarjeta actividad-reciente">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Actividad reciente</h2>
          <p className="tarjeta-encabezado-subtitulo">Movimientos de tus cuentas personales</p>
        </div>
        <span className="icono-suave">
          <Icono nombre="actividad" tamano={19} />
        </span>
      </header>

      {error && <MensajeError mensaje={error.mensaje} />}

      {cargando && movimientos.length === 0 && <p className="actividad-cargando">Cargando movimientos…</p>}

      {!cargando && !error && movimientos.length === 0 && (
        <EstadoVacio titulo="Sin movimientos todavía" descripcion="Aquí aparecerán tus ingresos y gastos." />
      )}

      {movimientos.length > 0 && (
        <ul className="actividad-lista">
          {movimientos.map(({ movimiento, cuentaNombre }) => {
            const esGasto = movimiento.tipo === "Gasto";
            // Si fue corregido se muestra el monto que vale hoy (el núcleo ya lo envía formateado)
            const monto = (movimiento.corregido && movimiento.monto_vigente_formateado) || movimiento.monto_formateado;
            // Segunda línea: nota (si hay) · fecha · cuenta
            const detalle = [movimiento.descripcion, formatearFecha(movimiento.fecha), cuentaNombre]
              .filter(Boolean)
              .join(" · ");

            return (
              <li key={movimiento.id}>
                <button type="button" className="actividad-fila" onClick={() => onAbrirCuenta(movimiento.cuenta_id)}>
                  {/* Ícono: el dinero sale (gasto, rojo) o entra (ingreso, verde) */}
                  <span className={esGasto ? "actividad-icono actividad-icono--gasto" : "actividad-icono actividad-icono--ingreso"}>
                    <Icono nombre={esGasto ? "gasto" : "ingreso"} tamano={19} />
                  </span>

                  <span className="actividad-datos">
                    <strong className="actividad-categoria">
                      {movimiento.categoria_nombre}
                      {movimiento.corregido && <span className="insignia insignia--sube">Corregido</span>}
                    </strong>
                    <small className="actividad-detalle">{detalle}</small>
                  </span>

                  <strong
                    className={esGasto ? "actividad-monto monto actividad-monto--gasto" : "actividad-monto monto actividad-monto--ingreso"}
                  >
                    {esGasto ? "− " : "+ "}
                    {monto}
                  </strong>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

export default ActividadReciente
