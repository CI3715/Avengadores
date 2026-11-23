// AvisoCopiaLocal.tsx — Franja "Sin conexión: mostrando datos guardados · actualizado 22/11/2026 19:15" (Entrega 7, RNF-17).
// Aparece en "Grupos" y en el detalle de un grupo cuando el servidor no respondió y Rust mostró la última copia guardada
// en este dispositivo. Deja claro que esos datos no son en tiempo real y ofrece volver a intentar.
import Icono from "../../componentes/comunes/Icono";
import { formatearFechaHora } from "../../utilidades/fechas";

interface AvisoCopiaLocalProps {
  actualizadoEn: string | null; // fecha y hora ISO de la copia
  texto: string;                // qué se puede hacer y qué no mientras tanto
  onReintentar: () => void;
}

function AvisoCopiaLocal({ actualizadoEn, texto, onReintentar }: AvisoCopiaLocalProps) {
  return (
    <div className="aviso-copia-local" role="status">
      <Icono nombre="sin-conexion" tamano={19} />
      <p>
        <strong>
          Sin conexión: mostrando datos guardados
          {actualizadoEn ? ` · actualizado ${formatearFechaHora(actualizadoEn)}` : ""}.
        </strong>{" "}
        {texto}
      </p>
      <button type="button" className="boton boton--secundario boton-chico" onClick={onReintentar}>
        <Icono nombre="recargar" tamano={14} />
        Reintentar
      </button>
    </div>
  );
}

export default AvisoCopiaLocal
