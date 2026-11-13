// AmigosConectados.tsx — Tarjeta "Finanzas privadas. Amigos conectados." de Mis cuentas, al lado de "Actividad reciente".
// Recuerda que el libro personal es local y lleva a la pantalla Amigos.
import Icono from "../../componentes/comunes/Icono";

interface AmigosConectadosProps {
  onIrAAmigos: () => void;
}

function AmigosConectados({ onIrAAmigos }: AmigosConectadosProps) {
  return (
    <section className="amigos-conectados">
      <span className="amigos-conectados-icono">
        <Icono nombre="escudo" tamano={22} />
      </span>
      <div>
        <h2>
          Finanzas privadas.
          <br />
          Amigos conectados.
        </h2>
        <p>Tu libro es local; solo compartes los gastos que agregas a un grupo.</p>
        <button type="button" className="amigos-conectados-boton" onClick={onIrAAmigos}>
          Ver mis amigos
          <Icono nombre="siguiente" tamano={15} />
        </button>
      </div>
    </section>
  );
}

export default AmigosConectados
