// FilaMovimiento.tsx — Fila de un movimiento en el detalle de la cuenta: categoría, fecha, tipo, nota, monto con signo, la marca "- Corregido" y el botón "Corregir".
// El monto es monto_formateado tal como lo entrega el núcleo; aquí solo se le antepone + o − según el tipo (no se calcula nada).
// La única acción posible es "Corregir": no hay opción para editar ni eliminar (INV-04).
import { formatearFecha } from "../../utilidades/fechas";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";

interface FilaMovimientoProps {
  movimiento: MovimientoDetalleDto;
  onCorregir: (movimiento: MovimientoDetalleDto) => void; // abre la ventana de corrección para este movimiento
}

function FilaMovimiento({ movimiento, onCorregir }: FilaMovimientoProps) {
  const esGasto = movimiento.tipo === "Gasto";
  const esAjuste = movimiento.tipo === "Ajuste";
  // Si es ajuste, un delta que empiece por "-" disminuye el saldo; si no, suma a favor del saldo
  const esAjusteNegativo = esAjuste && movimiento.monto_vigente.startsWith("-");
  const esNegativo = esGasto || esAjusteNegativo;

  return (
    <li className={`movimiento ${esAjuste ? "movimiento--ajuste" : ""}`}>
      <div className="movimiento-datos">
        {/* Primera línea: categoría y, si aplica, la marca de corregido */}
        <p className="movimiento-categoria">
          {movimiento.categoria_nombre}
          {movimiento.corregido && <span className="marca marca--corregido">- Corregido</span>}
        </p>
        {/* Segunda línea: fecha y tipo */}
        <p className="movimiento-detalle">
          {formatearFecha(movimiento.fecha)} · {esAjuste ? "Ajuste contable" : movimiento.tipo}
        </p>
        {/* La nota o detalle explicativo del ajuste */}
        {movimiento.descripcion && <p className="movimiento-nota">{movimiento.descripcion}</p>}
      </div>

      {/* Lado derecho: monto y botón para corregir */}
      <div className="movimiento-lado">
        {/* Negativo en rojo con "−", positivo en verde con "+" */}
        <span
          className={
            esNegativo
              ? "movimiento-monto monto movimiento-monto--gasto"
              : "movimiento-monto monto movimiento-monto--ingreso"
          }
        >
          {esNegativo ? "− " : "+ "}
          {movimiento.monto_formateado}
        </span>

        {/* Los ajustes no se corrigen directamente; siempre se corrige el movimiento original */}
        {!esAjuste && (
          <button type="button" className="boton-corregir" onClick={() => onCorregir(movimiento)}>
            Corregir
          </button>
        )}
      </div>
    </li>
  );
}

export default FilaMovimiento;
