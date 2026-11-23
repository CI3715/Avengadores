// ActividadReciente.tsx — Tarjeta "Actividad reciente" de Mis cuentas: los últimos gastos e ingresos de todas las cuentas.
// Cada fila muestra la categoría (con la marca "Corregido" si tiene ajustes), la nota, la fecha, la cuenta y el monto con signo.
// Al tocar una fila se abre el detalle de su cuenta. Los montos llegan ya formateados por el núcleo; aquí solo se les pone + o −.
// Entrega 7: tu parte de un gasto de grupo (es_de_grupo, lo dice el núcleo) lleva el ícono de grupo, el título
// "Grupo · Concepto" y la etiqueta "Gasto de grupo".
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
            const esDeGrupo = movimiento.es_de_grupo;
            // Si fue corregido se muestra el monto que vale hoy (el núcleo ya lo envía formateado)
            const monto = (movimiento.corregido && movimiento.monto_vigente_formateado) || movimiento.monto_formateado;
            // Título: la categoría o, si es de grupo, "Grupo · Concepto"
            const titulo = esDeGrupo ? movimiento.descripcion || movimiento.categoria_nombre : movimiento.categoria_nombre;
            // Segunda línea: nota (si hay y no es el título) · fecha · cuenta
            const detalle = [esDeGrupo ? null : movimiento.descripcion, formatearFecha(movimiento.fecha), cuentaNombre]
              .filter(Boolean)
              .join(" · ");
            // Ícono: de grupo (azul), el dinero sale (gasto, rojo) o entra (ingreso, verde)
            const claseIcono = esDeGrupo
              ? "actividad-icono actividad-icono--grupo"
              : esGasto
                ? "actividad-icono actividad-icono--gasto"
                : "actividad-icono actividad-icono--ingreso";

            return (
              <li key={movimiento.id}>
                <button type="button" className="actividad-fila" onClick={() => onAbrirCuenta(movimiento.cuenta_id)}>
                  <span className={claseIcono}>
                    <Icono nombre={esDeGrupo ? "grupo" : esGasto ? "gasto" : "ingreso"} tamano={19} />
                  </span>

                  <span className="actividad-datos">
                    <strong className="actividad-categoria">
                      {titulo}
                      {esDeGrupo && (
                        <span className="etiqueta-gasto-grupo">
                          <Icono nombre="grupo" tamano={12} />
                          Gasto de grupo
                        </span>
                      )}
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
