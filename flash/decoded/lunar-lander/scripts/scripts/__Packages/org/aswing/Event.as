class org.aswing.Event
{
   var _argumets;
   var _source;
   var _type;
   function Event(source, type, additionalParams)
   {
      this._source = source;
      this._type = type;
      this._argumets = [this._source].concat(additionalParams);
   }
   function getType()
   {
      return this._type;
   }
   function getSource()
   {
      return this._source;
   }
   function getArguments()
   {
      return this._argumets;
   }
}
