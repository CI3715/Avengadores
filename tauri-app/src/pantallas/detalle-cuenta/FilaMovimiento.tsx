// FilaMovimiento.tsx — Fila de un movimiento en el detalle de la cuenta: categoría, fecha, tipo, nota, monto con signo y la marca "Corregido".
// El monto es monto_formateado tal como lo entrega el núcleo; aquí solo se le antepone + o − según el tipo (no se calcula nada).
// No hay opción para editar ni eliminar (INV-04).
import { formatearFecha } from "../../utilidades/fechas";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";

interface FilaMovimientoProps {
  movimiento: MovimientoDetalleDto;
}

function FilaMovimiento({ movimiento }: FilaMovimientoProps) {
  const esGasto = movimiento.tipo === "Gasto";

  return (
    <li className="movimiento">
      <div className="movimiento-datos">
        {/* Primera línea: categoría y, si aplica, la marca de corregido */}
        <p className="movimiento-categoria">
          {movimiento.categoria_nombre}
          {movimiento.corregido && <span className="marca marca--corregido">Corregido</span>}
        </p>
        {/* Segunda línea: fecha y tipo */}
        <p className="movimiento-detalle">
          {formatearFecha(movimiento.fecha)} · {movimiento.tipo}
        </p>
        {/* La nota es opcional: solo se muestra si se escribió */}
        {movimiento.descripcion && <p className="movimiento-nota">{movimiento.descripcion}</p>}
      </div>

      {/* Gasto en rojo con "−", ingreso en verde con "+" */}
      <span className={esGasto ? "movimiento-monto monto movimiento-monto--gasto" : "movimiento-monto monto movimiento-monto--ingreso"}>
        {esGasto ? "− " : "+ "}
        {movimiento.monto_formateado}
      </span>
    </li>
  );
}

export default FilaMovimiento
