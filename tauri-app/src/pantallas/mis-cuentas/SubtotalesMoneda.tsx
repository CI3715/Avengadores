// SubtotalesMoneda.tsx — Muestra un subtotal por cada moneda (SubtotalMonedaDto[]) tal como los calcula el núcleo. Nunca suma montos de monedas distintas ni muestra un total consolidado (INV-02).
import type { SubtotalMonedaDto } from "../../tipos/cuenta";

interface SubtotalesMonedaProps {
  subtotales: SubtotalMonedaDto[];
}

function SubtotalesMoneda({ subtotales }: SubtotalesMonedaProps) {
  return (
    <footer className="subtotales">
      <p className="subtotales-titulo">Subtotal por moneda</p>

      <ul className="subtotales-lista">
        {subtotales.map((subtotal) => (
          <li key={subtotal.moneda} className="subtotal">
            <span className="subtotal-codigo">{subtotal.moneda}</span>
            <span className="subtotal-monto monto">{subtotal.total_formateado}</span>
          </li>
        ))}
      </ul>

      <p className="subtotales-nota">Los montos de monedas distintas no se suman.</p>
    </footer>
  );
}

export default SubtotalesMoneda
