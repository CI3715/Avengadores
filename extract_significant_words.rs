fn extraer_palabras_significativas(texto_normalizado: &str) -> Vec<String> {
    let stopwords = [
        "de", "con", "para", "del", "los", "las", "por", "una", "uno", "que", "sin"
    ];
    
    texto_normalizado
        .split_whitespace()
        .filter(|palabra| palabra.len() >= 3)
        .filter(|palabra| !stopwords.contains(palabra))
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palabras_significativas() {
        let texto = "este es un texto de prueba para verificar la función";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, vec!["este", "texto", "prueba", "verificar", "función"]);
    }

    #[test]
    fn test_con_stopwords() {
        let texto = "el de la con para del los las por una uno que sin";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, Vec::<String>::new());
    }

    #[test]
    fn test_palabras_cortas() {
        let texto = "a b c de el la para";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, Vec::<String>::new());
    }

    #[test]
    fn test_mezcla() {
        let texto = "este es un texto para probar la función de extracción";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, vec!["texto", "probar", "función", "extracción"]);
    }

    #[test]
    fn test_vacio() {
        let texto = "";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, Vec::<String>::new());
    }

    #[test]
    fn test_espacios() {
        let texto = "   este   es   un   texto   ";
        let resultado = extraer_palabras_significativas(texto);
        assert_eq!(resultado, vec!["este", "texto"]);
    }
}