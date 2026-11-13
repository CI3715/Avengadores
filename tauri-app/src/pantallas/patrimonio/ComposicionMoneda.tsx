// ComposicionMoneda.tsx — Tarjeta "Composición por moneda" de Patrimonio: el subtotal de cada moneda en su propia moneda,
// tal como lo calcula el núcleo a la fecha consultada. Nunca se suman monedas distintas aquí (INV-02): eso es el total consolidado.
import type { SubtotalMonedaDto } from "../../tipos/cuenta";
import type { MonedaDto } from "../../tipos/moneda";

interface ComposicionMonedaProps {
  subtotales: SubtotalMonedaDto[]; // uno por moneda con cuentas
  monedas: MonedaDto[];            // catálogo, solo para mostrar el nombre de cada moneda
}

function ComposicionMoneda({ subtotales, monedas }: ComposicionMonedaProps) {
  return (
    <section className="tarjeta patrimonio-tarjeta">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Composición por moneda</h2>
          <p className="tarjeta-encabezado-subtitulo">Valores originales, sin mezclar unidades</p>
        </div>
      </header>

      <ul className="composicion-lista">
        {subtotales.map((subtotal, indice) => (
          <li key={subtotal.moneda} className="composicion-fila">
            {/* Punto de color, uno distinto por moneda (se repiten si hay más de seis) */}
            <span className={`composicion-punto composicion-punto--${(indice % 6) + 1}`} />
            <span className="composicion-nombre">
              {monedas.find((m) => m.codigo === subtotal.moneda)?.nombre ?? subtotal.moneda}
              <small>{subtotal.moneda}</small>
            </span>
            <strong className="monto">{subtotal.total_formateado}</strong>
          </li>
        ))}
      </ul>
    </section>
  );
}

export default ComposicionMoneda
