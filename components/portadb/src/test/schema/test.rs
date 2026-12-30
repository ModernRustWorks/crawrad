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
    assert_eq!(map_mysql_type("int(10) unsigned"), DataType::Integer);
    assert_eq!(map_mysql_type("enum('int','blob')"), DataType::Text);
    assert_eq!(map_mysql_type("point"), DataType::Text);
}

#[test]
fn map_postgres_type_takes_no_length_of_time_for_a_number() {
    assert_eq!(map_postgres_type("integer"), DataType::Integer);
    assert_eq!(map_postgres_type("bigserial"), DataType::Integer);
    assert_eq!(map_postgres_type("interval"), DataType::Text);
    assert_eq!(map_postgres_type("point"), DataType::Text);
}

#[test]
fn map_sqlserver_type_maps_standard_sqlserver_types() {
    assert_eq!(map_sqlserver_type("int"), DataType::Integer);
    assert_eq!(map_sqlserver_type("bigint"), DataType::Integer);
    assert_eq!(map_sqlserver_type("smallint"), DataType::Integer);
    assert_eq!(map_sqlserver_type("tinyint"), DataType::Integer);
    assert_eq!(map_sqlserver_type("nvarchar"), DataType::Text);
    assert_eq!(map_sqlserver_type("varchar"), DataType::Text);
    assert_eq!(map_sqlserver_type("ntext"), DataType::Text);
    assert_eq!(map_sqlserver_type("uniqueidentifier"), DataType::Text);
    assert_eq!(map_sqlserver_type("xml"), DataType::Text);
    assert_eq!(map_sqlserver_type("float"), DataType::Real);
    assert_eq!(map_sqlserver_type("real"), DataType::Real);
    assert_eq!(map_sqlserver_type("decimal"), DataType::Real);
    assert_eq!(map_sqlserver_type("numeric"), DataType::Real);
    assert_eq!(map_sqlserver_type("money"), DataType::Real);
    assert_eq!(map_sqlserver_type("varbinary"), DataType::Blob);
    assert_eq!(map_sqlserver_type("image"), DataType::Blob);
    assert_eq!(map_sqlserver_type("bit"), DataType::Boolean);
    assert_eq!(map_sqlserver_type("datetime2"), DataType::Text);
    assert_eq!(map_sqlserver_type("date"), DataType::Text);
}
