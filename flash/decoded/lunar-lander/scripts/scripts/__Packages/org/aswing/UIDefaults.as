class org.aswing.UIDefaults extends org.aswing.util.HashMap
{
   var §get§;
   static var CREATE_METHOD_NAME = "createInstance";
   function UIDefaults()
   {
      super();
   }
   function put(key, value)
   {
      var _loc2_ = value != null ? super.put(key,value) : super.remove(key);
      return _loc2_;
   }
   function putDefaults(keyValueList)
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < keyValueList.length)
      {
         _loc3_ = keyValueList[_loc2_ + 1];
         if(_loc3_ == null)
         {
            super.remove(keyValueList[_loc2_]);
         }
         else
         {
            super.put(keyValueList[_loc2_],_loc3_);
         }
         _loc2_ += 2;
      }
   }
   function getUI(target)
   {
      var _loc2_ = org.aswing.plaf.ComponentUI(this.getInstance(target.getUIClassID()));
      if(_loc2_ == null)
      {
         _loc2_ = org.aswing.plaf.ComponentUI(this.getCreateInstance(target.getDefaultBasicUIClass()));
      }
      return _loc2_;
   }
   function getBoolean(key)
   {
      return eval(key) == true;
   }
   function getNumber(key)
   {
      return eval(key);
   }
   function getBorder(key)
   {
      var _loc2_ = org.aswing.border.Border(this.getInstance(key));
      if(_loc2_ == null)
      {
         _loc2_;
      }
      return _loc2_;
   }
   function getIcon(key)
   {
      var _loc2_ = org.aswing.Icon(this.getInstance(key));
      if(_loc2_ == null)
      {
         _loc2_;
      }
      return _loc2_;
   }
   function getColor(key)
   {
      var _loc2_ = org.aswing.ASColor(this.getInstance(key));
      if(_loc2_ == null)
      {
         _loc2_;
      }
      return _loc2_;
   }
   function getFont(key)
   {
      var _loc2_ = org.aswing.ASFont(this.getInstance(key));
      if(_loc2_ == null)
      {
         _loc2_;
      }
      return _loc2_;
   }
   function getInsets(key)
   {
      var _loc2_ = org.aswing.Insets(this.getInstance(key));
      if(_loc2_ == null)
      {
         _loc2_;
      }
      return _loc2_;
   }
   function getConstructor(key)
   {
      return Function(this["get"](key));
   }
   function getInstance(key, args)
   {
      var _loc2_ = this["get"](key);
      if(_loc2_ instanceof Function)
      {
         return this.getCreateInstance(Function(_loc2_),args);
      }
      return _loc2_;
   }
   function getCreateInstance(constructor, args)
   {
      var _loc1_ = constructor[CREATE_METHOD_NAME].apply(null,args);
      if(_loc1_ == null)
      {
         _loc1_ = new constructor();
      }
      return _loc1_;
   }
}
