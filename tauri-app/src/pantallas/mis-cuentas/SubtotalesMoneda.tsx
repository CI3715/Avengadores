// SubtotalesMoneda.tsx — Muestra un subtotal por cada moneda (SubtotalMonedaDto[]) tal como los calcula el núcleo. Nunca suma montos de monedas distintas ni muestra un total consolidado (INV-02).
import type { SubtotalMonedaDto } from "../../tipos/cuenta";

interface SubtotalesMonedaProps {
  subtotales: SubtotalMonedaDto[]; // uno por cada moneda que tenga al menos una cuenta
}

// Pie del panel de cuentas con los subtotales
function SubtotalesMoneda({ subtotales }: SubtotalesMonedaProps) {
  return (
    <footer className="subtotales">
      <p className="subtotales-titulo">Subtotal por moneda</p>

      {/* Código de la moneda en pequeño y el total ya formateado por el núcleo */}
      <ul className="subtotales-lista">
        {subtotales.map((subtotal) => (
          <li key={subtotal.moneda} className="subtotal">
            <span className="subtotal-codigo">{subtotal.moneda}</span>
            <span className="subtotal-monto monto">{subtotal.total_formateado}</span>
          </li>
        ))}
      </ul>

      {/* Recordatorio de la regla para el usuario */}
      <p className="subtotales-nota">Los montos de monedas distintas no se suman.</p>
    </footer>
  );
}

export default SubtotalesMoneda
