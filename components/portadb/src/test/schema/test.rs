use super::*;

#[test]
fn map_mysql_type_maps_standard_mysql_types() {
    assert_eq!(map_mysql_type("int"), DataType::Integer);
    assert_eq!(map_mysql_type("bigint"), DataType::Integer);
    assert_eq!(map_mysql_type("tinyint"), DataType::Integer);
    assert_eq!(map_mysql_type("varchar"), DataType::Text);
    assert_eq!(map_mysql_type("longtext"), DataType::Text);
    assert_eq!(map_mysql_type("json"), DataType::Text);
    assert_eq!(map_mysql_type("double"), DataType::Real);
    assert_eq!(map_mysql_type("float"), DataType::Real);
    assert_eq!(map_mysql_type("decimal"), DataType::Real);
    assert_eq!(map_mysql_type("blob"), DataType::Blob);
    assert_eq!(map_mysql_type("varbinary"), DataType::Blob);
    assert_eq!(map_mysql_type("boolean"), DataType::Boolean);
    assert_eq!(map_mysql_type("bit"), DataType::Boolean);
    assert_eq!(map_mysql_type("datetime"), DataType::Text);
    assert_eq!(map_mysql_type("date"), DataType::Text);
}
