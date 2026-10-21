// MensajeError.tsx — Caja para errores generales en lenguaje claro (qué pasó y qué hacer), nunca trazas técnicas (RNF-18). Si recibe onReintentar, muestra el botón "Reintentar".
import Icono from "./Icono";
import "./comunes.css";

interface MensajeErrorProps {
  mensaje: string;
  onReintentar?: () => void;
}

function MensajeError({ mensaje, onReintentar }: MensajeErrorProps) {
  return (
    <div className="mensaje-error" role="alert">
      <Icono nombre="alerta" />
      <p>{mensaje}</p>
      {onReintentar && (
        <button type="button" className="boton boton--secundario" onClick={onReintentar}>
          Reintentar
        </button>
      )}
    </div>
  );
}

export default MensajeError
