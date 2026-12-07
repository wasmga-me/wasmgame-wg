class org.aswing.util.HashMap
{
   var content;
   var keyContent;
   var length;
   var noneStringKeys;
   var noneStringMapedValues;
   function HashMap()
   {
      this.length = 0;
      this.content = new Object();
      this.keyContent = new Object();
      this.noneStringKeys = new Array();
      this.noneStringMapedValues = new Array();
   }
   function size()
   {
      return this.length;
   }
   function isEmpty()
   {
      return this.length == 0;
   }
   function keys()
   {
      var _loc4_ = new Array(this.length);
      var _loc3_ = 0;
      for(var _loc2_ in this.keyContent)
      {
         _loc4_[_loc3_] = this.keyContent[_loc2_];
         _loc3_ = _loc3_ + 1;
      }
      _loc2_ = 0;
      while(_loc2_ < this.noneStringKeys.length)
      {
         _loc4_[_loc3_ + _loc2_] = this.noneStringKeys[_loc2_];
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function values()
   {
      var _loc4_ = new Array(this.length);
      var _loc3_ = 0;
      for(var _loc2_ in this.content)
      {
         _loc4_[_loc3_] = this.content[_loc2_];
         _loc3_ = _loc3_ + 1;
      }
      _loc2_ = 0;
      while(_loc2_ < this.noneStringMapedValues.length)
      {
         _loc4_[_loc3_ + _loc2_] = this.noneStringMapedValues[_loc2_];
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function isStringKey(key)
   {
      return typeof key == "string" || key instanceof String;
   }
   function indexOfKey(key)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.noneStringKeys.length)
      {
         if(key === this.noneStringKeys[_loc2_])
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function indexOfValue(value)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.noneStringMapedValues.length)
      {
         if(value === this.noneStringMapedValues[_loc2_])
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function containsValue(value)
   {
      for(var _loc3_ in this.content)
      {
         if(this.content[_loc3_] === value)
         {
            return true;
         }
      }
      if(this.indexOfValue(value) >= 0)
      {
         return true;
      }
      return false;
   }
   function containsKey(key)
   {
      if(this.isStringKey(key))
      {
         if(this.content[key] != undefined)
         {
            return true;
         }
      }
      else if(this.indexOfKey(key) >= 0)
      {
         return true;
      }
      return false;
   }
   function §get§(key)
   {
      var _loc2_;
      var _loc3_;
      if(this.isStringKey(key))
      {
         _loc2_ = this.content[key];
         if(_loc2_ !== undefined)
         {
            return _loc2_;
         }
      }
      else
      {
         _loc3_ = this.indexOfKey(key);
         if(_loc3_ >= 0)
         {
            return this.noneStringMapedValues[_loc3_];
         }
      }
      return null;
   }
   function put(key, value)
   {
      if(key == undefined)
      {
         trace("cannot put a value with undefined or null key!");
         return undefined;
      }
      var _loc3_ = this.containsKey(key);
      if(!_loc3_)
      {
         this.length++;
      }
      var _loc6_ = this["get"](key);
      var _loc4_;
      if(this.isStringKey(key))
      {
         this.content[key] = value;
         this.keyContent[key] = key;
      }
      else if(!_loc3_)
      {
         this.noneStringKeys.push(key);
         this.noneStringMapedValues.push(value);
      }
      else
      {
         _loc4_ = this.indexOfKey(key);
         this.noneStringKeys[_loc4_] = key;
         this.noneStringMapedValues[_loc4_] = value;
      }
      return _loc6_;
   }
   function remove(key)
   {
      var _loc5_ = this.containsKey(key);
      if(!_loc5_)
      {
         return null;
      }
      var _loc4_;
      var _loc3_;
      if(this.isStringKey(key))
      {
         _loc4_ = this.content[key];
         delete this.content[key];
         delete this.keyContent[key];
      }
      else
      {
         _loc3_ = this.indexOfKey(key);
         _loc4_ = this.noneStringMapedValues[_loc3_];
         this.noneStringKeys.splice(_loc3_,1);
         this.noneStringMapedValues.splice(_loc3_,1);
      }
      this.length--;
      return _loc4_;
   }
   function putArray(Arr, key)
   {
      var _loc2_ = 0;
      while(_loc2_ < Arr.length)
      {
         this.put(key + _loc2_,Arr[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
   }
   function clear()
   {
      this.length = 0;
      this.content = new Object();
      this.keyContent = new Object();
      this.noneStringKeys = new Array();
      this.noneStringMapedValues = new Array();
   }
   function clone()
   {
      var _loc3_ = new org.aswing.util.HashMap();
      for(var _loc2_ in this.content)
      {
         _loc3_.put(this.keyContent[_loc2_],this.content[_loc2_]);
      }
      _loc2_ = 0;
      while(_loc2_ < this.noneStringKeys.length)
      {
         _loc3_.put(this.noneStringKeys[_loc2_],this.noneStringMapedValues[_loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      return _loc3_;
   }
   function toString()
   {
      var _loc3_ = this.keys();
      var _loc5_ = this.values();
      var _loc4_ = "HashMap Content:\n";
      var _loc2_ = 0;
      while(_loc2_ < _loc3_.length)
      {
         _loc4_ += _loc3_[_loc2_] + " -> " + _loc5_[_loc2_] + "\n";
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
}
