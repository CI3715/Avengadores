// ListaMovimientos.tsx — Lista de movimientos de una cuenta, del más reciente al más antiguo (el orden lo entrega el núcleo), concluyendo con el saldo inicial de apertura.
// Los gastos de grupo solo ofrecen "Ver en el grupo" si el grupo está entre los que todavía puedes ver (sin enlaces rotos).
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import FilaMovimiento from "./FilaMovimiento";
import { formatearFecha } from "../../utilidades/fechas";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";

interface ListaMovimientosProps {
  movimientos: MovimientoDetalleDto[];
  saldoInicialFormateado?: string;
  fechaCreacion?: string;
  onCorregir: (movimiento: MovimientoDetalleDto) => void; // se pasa a cada fila para su botón "Corregir"
  gruposAccesibles?: Set<string>;                         // grupos de los que todavía eres miembro
  onVerGrupo?: (grupoId: string) => void;
}

function ListaMovimientos({
  movimientos,
  saldoInicialFormateado,
  fechaCreacion,
  onCorregir,
  gruposAccesibles,
  onVerGrupo,
}: ListaMovimientosProps) {
  // Si no hay movimientos ni saldo inicial
  if (movimientos.length === 0 && !saldoInicialFormateado) {
    return (
      <EstadoVacio
        titulo="Aún no hay movimientos"
        descripcion="Cuando registres un gasto o un ingreso en esta cuenta, aparecerá aquí."
      />
    );
  }

  return (
    <ul className="lista-movimientos">
      {movimientos.map((movimiento) => {
        const puedeVerGrupo = Boolean(movimiento.grupo_id && gruposAccesibles?.has(movimiento.grupo_id));
        return (
          <FilaMovimiento
            key={movimiento.id}
            movimiento={movimiento}
            onCorregir={onCorregir}
            onVerGrupo={puedeVerGrupo ? onVerGrupo : undefined}
          />
        );
      })}

      {saldoInicialFormateado && (
        <li className="movimiento movimiento--saldo-inicial">
          <div className="movimiento-datos">
            <p className="movimiento-categoria">Saldo inicial</p>
            <p className="movimiento-detalle">
              {fechaCreacion ? formatearFecha(fechaCreacion) : ""} · Apertura de cuenta
            </p>
          </div>
          <div className="movimiento-lado">
            <span className="movimiento-monto monto movimiento-monto--neutro">
              — {saldoInicialFormateado}
            </span>
          </div>
        </li>
      )}
    </ul>
  );
}

export default ListaMovimientos;
