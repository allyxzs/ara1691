
#[test] fn demo_ok(){let r=ara1691::analyze(ara1691::DEMO).unwrap();assert_eq!(r.count,5);assert!((r.score-73.0).abs()<0.001);assert_eq!(r.metrics.len(),5);}
#[test] fn invalid(){assert!(ara1691::analyze("{}").is_err());}
#[test] fn trilingual(){let p=ara1691::page_html();
 for needle in ["data-lang=\"pt\"","data-lang=\"es\"","localStorage","\"en\"","\"pt\"","\"es\""]{assert!(p.contains(needle),"{}",needle);}
 // identical key sets: each dictionary carries the same 11 keys
 for key in ["title","subtitle","demo","run","input","result","score","count","health","hero","ready","error"]{
   assert_eq!(p.matches(&format!("\"{}\":",key)).count(),3,"key {}",key);}}
#[test] fn readmes(){for f in ["README.md","README.pt-BR.md","README.es.md"]{
  let t=std::fs::read_to_string(f).unwrap();assert!(t.contains("README.es.md")&&t.contains("assets/demo.gif"));}}
#[test] fn grafico_deterministic(){assert_eq!(ara1691::grafico_svg(),ara1691::grafico_svg());}
