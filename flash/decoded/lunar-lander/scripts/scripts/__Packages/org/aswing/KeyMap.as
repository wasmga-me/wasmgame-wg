class org.aswing.KeyMap
{
   var map;
   function KeyMap()
   {
      this.map = new org.aswing.util.HashMap();
   }
   function registerKeyAction(key, func, contex)
   {
      if(contex != undefined)
      {
         func = org.aswing.util.Delegate.create(contex,func);
      }
      this.map.put(getCodec(key),{key:key,func:func});
   }
   function unregisterKeyAction(key)
   {
      this.map.remove(getCodec(key));
   }
   function getKeyAction(key)
   {
      return this.getKeyActionWithCodec(getCodec(key));
   }
   function getKeyActionWithCodec(codec)
   {
      return this.map["get"](codec).func;
   }
   function fireKeyAction(keySequence)
   {
      var _loc2_ = getCodecWithKeySequence(keySequence);
      var _loc3_ = this.getKeyActionWithCodec(_loc2_);
      _loc3_();
   }
   function containsKey(key)
   {
      return this.map.containsKey(getCodec(key));
   }
   static function getCodec(key)
   {
      return getCodecWithKeySequence(key.getCodeSequence());
   }
   static function getCodecWithKeySequence(keySequence)
   {
      return keySequence.join("|");
   }
}
