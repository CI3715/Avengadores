// TasasUtilizadas.tsx — Tarjeta "Tasas utilizadas" de Patrimonio: cada tasa que aplicó el núcleo para convertir a la moneda base,
// con su valor, fecha y fuente, y la marca "Inversa" si se usó en sentido contrario (RF-CAM-04: el total declara qué tasas usó).
// Reemplaza a la antigua ventana "Ver tasas usadas". Todo viene del núcleo; aquí no se convierte nada.
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaUtilizadaDto } from "../../tipos/patrimonio";

interface TasasUtilizadasProps {
  tasas: TasaUtilizadaDto[];
}

function TasasUtilizadas({ tasas }: TasasUtilizadasProps) {
  return (
    <section className="tarjeta patrimonio-tarjeta">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Tasas utilizadas</h2>
          <p className="tarjeta-encabezado-subtitulo">Trazabilidad completa de cada conversión</p>
        </div>
      </header>

      {/* Sin conversiones: todas las cuentas ya están en la moneda base */}
      {tasas.length === 0 ? (
        <p className="tasas-utilizadas-vacio">No se necesitan conversiones para las monedas presentes.</p>
      ) : (
        <ul className="tasas-utilizadas-lista">
          {tasas.map((tasa) => (
            <li key={`${tasa.par}-${tasa.fecha}-${tasa.fuente}`} className="tasas-utilizadas-fila">
              {/* "1 USD = 887,00 VES" (con formato local cuando el núcleo lo envía) */}
              <strong className="monto">{tasa.par_formateado ?? tasa.par}</strong>
              <small>
                {formatearFecha(tasa.fecha)} · {tasa.fuente}
                {/* La inversa se usa cuando solo existe la tasa de la moneda base hacia esa moneda */}
                {tasa.es_inversa && <span className="insignia insignia--neutra">Inversa</span>}
              </small>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export default TasasUtilizadas
