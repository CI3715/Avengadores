// TasasPantalla.tsx — Pantalla "Tasas de cambio" (Entrega 4, RF-CAM-03, RF-CAM-06).
// Se elige una moneda de destino ("Ver tasas hacia") y se muestra una tarjeta por cada moneda con su tasa vigente hacia ella,
// más una tarjeta para registrar otra. El orden y la tasa vigente los decide el núcleo; aquí solo se agrupan para mostrarlas.
// Las tarjetas cuya tasa usó el núcleo en el patrimonio de hoy llevan la marca "Usada en tu patrimonio".
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import TarjetaTasa from "./TarjetaTasa";
import FormularioTasa from "./FormularioTasa";
import { useTasas } from "../../hooks/useTasas";
import { useMonedas } from "../../hooks/useMonedas";
import { usePatrimonio } from "../../hooks/usePatrimonio";
import { fechaDeHoy } from "../../utilidades/fechas";
import type { RegistrarTasaPayload, TasaHistorialDto } from "../../tipos/tasa";
import "./tasas.css";

interface TasasPantallaProps {
  onAbrirPar: (origen: string, destino: string) => void; // abre el historial del par elegido
}

function TasasPantalla({ onAbrirPar }: TasasPantallaProps) {
  const { tasas, cargando, error, recargar, registrarTasa } = useTasas();
  const { monedas } = useMonedas();
  // Patrimonio de hoy: solo para saber qué tasas usó el núcleo y marcarlas "Usada en tu patrimonio"
  const { patrimonio, recargar: recargarPatrimonio } = usePatrimonio(fechaDeHoy());
  const idsUsadas = new Set((patrimonio?.tasas_utilizadas ?? []).map((t) => t.tasa_id));

  // Registra la tasa y vuelve a pedir el patrimonio, porque la nueva tasa puede pasar a ser la usada
  async function registrarYActualizar(payload: RegistrarTasaPayload) {
    const tasa = await registrarTasa(payload);
    await recargarPatrimonio();
    return tasa;
  }
  // Moneda de destino elegida en "Ver tasas hacia" ("" = todavía no elegida)
  const [hacia, setHacia] = useState("");
  // true mientras está abierta la ventana "Nueva tasa"
  const [formularioAbierto, setFormularioAbierto] = useState(false);

  // Mientras el usuario no elija, se muestran las tasas hacia VES (primera moneda del catálogo)
  const destino = hacia || monedas[0]?.codigo || "";
  const monedaDestino = monedas.find((m) => m.codigo === destino);

  // Una tarjeta por moneda de origen, en el orden del catálogo. El núcleo entrega las tasas de la vigente
  // a la más antigua, así que la primera que aparece para cada par es la vigente.
  const vigentes = monedas
    .filter((moneda) => moneda.codigo !== destino)
    .map((moneda) =>
      tasas.find((tasa) => tasa.moneda_origen === moneda.codigo && tasa.moneda_destino === destino),
    )
    .filter((tasa): tasa is TasaHistorialDto => tasa !== undefined);

  return (
    <>
      <CabeceraPagina
        titulo="Tasas de cambio"
        subtitulo={monedaDestino ? `Cuánto vale 1 unidad de cada moneda en ${monedaDestino.nombre} (${destino})` : undefined}
      />

      <div className="page-contenido">
        {/* Barra: selector de moneda de destino a la izquierda y "Nueva tasa" a la derecha */}
        <div className="tasas-barra">
          <div className="tasas-hacia">
            <CampoFormulario etiqueta="Ver tasas hacia" htmlFor="tasas-hacia">
              <select id="tasas-hacia" value={destino} onChange={(e) => setHacia(e.target.value)}>
                {monedas.map((m) => (
                  <option key={m.codigo} value={m.codigo}>
                    {m.codigo} · {m.nombre}
                  </option>
                ))}
              </select>
            </CampoFormulario>
          </div>

          <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
            <Icono nombre="mas" />
            Nueva tasa
          </button>
        </div>

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {cargando && tasas.length === 0 && <p className="tasas-cargando">Cargando tasas…</p>}

        {/* Tarjetas de las tasas vigentes y, al final, la tarjeta punteada para registrar otra */}
        {!(cargando && tasas.length === 0) && (
          <div className="tasas-grilla">
            {vigentes.map((tasa) => (
              <TarjetaTasa
                key={tasa.id}
                tasa={tasa}
                origen={monedas.find((m) => m.codigo === tasa.moneda_origen)}
                simboloDestino={monedaDestino?.simbolo ?? destino}
                usadaEnPatrimonio={idsUsadas.has(tasa.id)}
                onAbrir={() => onAbrirPar(tasa.moneda_origen, tasa.moneda_destino)}
              />
            ))}

            <button type="button" className="tarjeta-tasa-nueva" onClick={() => setFormularioAbierto(true)}>
              <Icono nombre="mas" tamano={22} />
              {vigentes.length === 0 ? `Registrar la primera tasa hacia ${destino}` : "Registrar otra tasa"}
            </button>
          </div>
        )}
      </div>

      {/* Ventana "Nueva tasa" con la moneda de destino ya elegida; al guardar, el hook recarga la lista */}
      {formularioAbierto && (
        <FormularioTasa
          destinoInicial={destino}
          onRegistrar={registrarYActualizar}
          onCerrar={() => setFormularioAbierto(false)}
        />
      )}
    </>
  );
}

export default TasasPantalla
