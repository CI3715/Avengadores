// MensajeError.tsx — Caja para errores generales en lenguaje claro (qué pasó y qué hacer), nunca trazas técnicas. 
// Si recibe onReintentar, muestra el botón "Reintentar".
import Icono from "./Icono";
import "./comunes.css";

interface MensajeErrorProps {
  mensaje: string;
  onReintentar?: () => void;
}

// Componente de presentación para mostrar un mensaje de error con un ícono y un botón opcional de reintento
function MensajeError({ mensaje, onReintentar }: MensajeErrorProps) {
  return (
    <div className="mensaje-error" role="alert"> {/*Se agrega el atributo role="alert" para que los lectores de pantalla anuncien el mensaje de error automáticamente*/}
      <Icono nombre="alerta" />
      <p>{mensaje}</p>
      {/*Si se proporciona la función onReintentar, se muestra un botón que llama a esa función al hacer clic */}
      {onReintentar && (
        <button type="button" className="boton boton--secundario" onClick={onReintentar}>
          Reintentar
        </button>
      )}
    </div>
  );
}

export default MensajeError
