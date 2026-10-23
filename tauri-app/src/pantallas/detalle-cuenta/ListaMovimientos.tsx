// ListaMovimientos.tsx — Lista de movimientos de una cuenta, del más reciente al más antiguo (el orden lo entrega el núcleo).
// Si todavía no hay movimientos, muestra un EstadoVacio.
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import FilaMovimiento from "./FilaMovimiento";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";

interface ListaMovimientosProps {
  movimientos: MovimientoDetalleDto[];
  onCorregir: (movimiento: MovimientoDetalleDto) => void; // se pasa a cada fila para su botón "Corregir"
}

function ListaMovimientos({ movimientos, onCorregir }: ListaMovimientosProps) {
  // Cuenta recién creada: aún no tiene movimientos
  if (movimientos.length === 0) {
    return (
      <EstadoVacio
        titulo="Aún no hay movimientos"
        descripcion="Cuando registres un gasto o un ingreso en esta cuenta, aparecerá aquí."
      />
    );
  }

  return (
    <ul className="lista-movimientos">
      {movimientos.map((movimiento) => (
        <FilaMovimiento key={movimiento.id} movimiento={movimiento} onCorregir={onCorregir} />
      ))}
    </ul>
  );
}

export default ListaMovimientos
