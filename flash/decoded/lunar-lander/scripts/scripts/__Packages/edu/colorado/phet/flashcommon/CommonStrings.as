class edu.colorado.phet.flashcommon.CommonStrings
{
   var common;
   var xml;
   function CommonStrings()
   {
      this.common = _level0.common;
      this.common.strings = this;
      this.xml = new XML();
      this.xml.ignoreWhite = true;
      this.xml.parseXML(this.common.getCommonXML());
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function §get§(key, defaultString, formatArray)
   {
      var _loc4_ = "keyNotFound";
      var _loc5_ = this.xml.firstChild.childNodes;
      var _loc3_ = null;
      var _loc2_ = 0;
      while(_loc2_ < _loc5_.length)
      {
         _loc3_ = XMLNode(_loc5_[_loc2_]);
         if(_loc3_.attributes.key == key)
         {
            _loc4_ = _loc3_.attributes.value;
            if(_loc4_ != null)
            {
               break;
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      if((_loc4_ == "keyNotFound" || _loc4_ == null) && defaultString != undefined)
      {
         _loc4_ = defaultString;
         this.debug("WARNING CommonStrings: cannot find common string for \'" + key + "\', using default instead.\n");
      }
      if(formatArray != undefined)
      {
         return this.format(_loc4_,formatArray);
      }
      return _loc4_;
   }
   function format(pattern, args)
   {
      var _loc3_ = "";
      var _loc7_ = pattern.length;
      var _loc1_ = 0;
      var _loc4_;
      var _loc5_;
      var _loc6_;
      var _loc8_;
      while(_loc1_ < _loc7_)
      {
         _loc4_ = pattern.charAt(_loc1_);
         if(_loc4_ == "\\" && _loc1_ < _loc7_ - 1 && (pattern.charAt(_loc1_ + 1) == "{" || pattern.charAt(_loc1_ + 1) == "}"))
         {
            _loc1_ = _loc1_ + 1;
            _loc3_ += pattern.charAt(_loc1_);
         }
         else if(_loc4_ == "\\" && _loc1_ < _loc7_ - 1 && pattern.charAt(_loc1_ + 1) == "\\")
         {
            _loc1_ = _loc1_ + 1;
            _loc3_ += "\\";
         }
         else if(_loc4_ == "{")
         {
            _loc5_ = pattern.indexOf("}",_loc1_);
            if(_loc5_ == -1)
            {
               _loc3_ += pattern.charAt(_loc1_);
            }
            else
            {
               _loc6_ = new Number(pattern.substring(_loc1_ + 1,_loc5_));
               _loc8_ = args[_loc6_];
               if(_loc8_ != undefined)
               {
                  _loc3_ += args[_loc6_];
                  _loc1_ = _loc5_;
               }
               else
               {
                  _loc3_ += pattern.charAt(_loc1_);
               }
            }
         }
         else
         {
            _loc3_ += pattern.charAt(_loc1_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc3_;
   }
}
