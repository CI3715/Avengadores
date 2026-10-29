// VentanaTasasUsadas.tsx — Ventana "Tasas usadas" que se abre desde el total consolidado: lista cada tasa que aplicó el núcleo
// con su valor, fecha y fuente, y si se usó la inversa (RF-CAM-04: el total declara qué tasas usó).
import Modal from "../../componentes/comunes/Modal";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaUtilizadaDto } from "../../tipos/patrimonio";

interface VentanaTasasUsadasProps {
  tasas: TasaUtilizadaDto[];
  monedaBase: string;
  onCerrar: () => void;
}

function VentanaTasasUsadas({ tasas, monedaBase, onCerrar }: VentanaTasasUsadasProps) {
  return (
    <Modal
      titulo="Tasas usadas"
      subtitulo={`Para convertir cada moneda a ${monedaBase}`}
      onCerrar={onCerrar}
      pie={
        <button type="button" className="boton boton--secundario" onClick={onCerrar}>
          Cerrar
        </button>
      }
    >
      <ul className="tasas-usadas">
        {tasas.map((tasa) => (
          <li key={`${tasa.par}-${tasa.fecha}-${tasa.fuente}`} className="tasa-usada">
            {/* "1 USD = 887,00 VES" (con formato local cuando el núcleo lo envíe) */}
            <p className="tasa-usada-par monto">{tasa.par_formateado ?? tasa.par}</p>
            <p className="tasa-usada-detalle">
              {formatearFecha(tasa.fecha)} · {tasa.fuente}
              {/* La inversa se usa cuando solo existe la tasa de la moneda base hacia esa moneda */}
              {tasa.es_inversa && <span className="insignia insignia--neutra">Inversa</span>}
            </p>
          </li>
        ))}
      </ul>
    </Modal>
  );
}

export default VentanaTasasUsadas
