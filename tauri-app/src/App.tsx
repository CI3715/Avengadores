import { useState, useEffect } from "react";
import axios from "axios";

function App() {

  const {data, loading, error} = Fetchinador('http://127.0.0.1:3000/ping')

  if(loading) return <p>Cargando...</p>
  if(error) return <p>coño</p>

  console.log("hola")
  return(
    <div className="App">
      <h1> Cuentas Claras </h1>

      <div>
        <ul>
          <p>{data.estado}</p>
          <p>{data.mensaje}</p>
          <p>{data.version}</p>
          <p>{data.timestamp}</p>
        </ul>
      </div>
    </div>
  );
}


export function Fetchinador(url: any){
    const [data, setData] = useState(null);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);
    const [statusCode, setStatusCode] = useState(-1);

    useEffect(() => {
        axios.get(url)
        .then((response) => {
          setData(response.data);
          setStatusCode(response.status)
        })
        .catch((error) => {
          if(error.response){ // EL SERVIDOR RESPONDIO, pero con error... ñoelamadre
            setStatusCode(error.response.status)
          }
          else if(error.request){ // y este adicional para cuando el server esta apagafo y no recive respuesta
            setStatusCode(0)
          }
          setError(error.message)
        } )
        .finally(() => setLoading(false)
        )
    }, [])
    
    return {data, loading, error}
}

export default App