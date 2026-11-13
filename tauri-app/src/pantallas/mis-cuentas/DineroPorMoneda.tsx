// DineroPorMoneda.tsx — Tarjeta "Tu dinero por moneda" de Mis cuentas: un subtotal por cada moneda, tal como los calcula el núcleo.
// Nunca suma montos de monedas distintas ni muestra un total entre monedas (INV-02); para eso está el banner de patrimonio.
import type { SubtotalMonedaDto } from "../../tipos/cuenta";

interface DineroPorMonedaProps {
  subtotales: SubtotalMonedaDto[]; // uno por cada moneda que tenga al menos una cuenta
}

function DineroPorMoneda({ subtotales }: DineroPorMonedaProps) {
  return (
    <section className="tarjeta dinero-por-moneda">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Tu dinero por moneda</h2>
          <p className="tarjeta-encabezado-subtitulo">Subtotales sin conversiones implícitas</p>
        </div>
      </header>

      {/* Código de la moneda en una etiqueta y el subtotal ya formateado por el núcleo */}
      <ul className="dinero-por-moneda-lista">
        {subtotales.map((subtotal) => (
          <li key={subtotal.moneda} className="dinero-por-moneda-fila">
            <span className="etiqueta-moneda">{subtotal.moneda}</span>
            <strong className="monto">{subtotal.total_formateado}</strong>
          </li>
        ))}
      </ul>

      <p className="dinero-por-moneda-nota">Los montos de monedas distintas no se suman.</p>
    </section>
  );
}

export default DineroPorMoneda
