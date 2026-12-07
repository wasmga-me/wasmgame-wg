class org.aswing.ElementCreater
{
   static var _instance;
   var _prefix = "aswing_e_";
   var _nextHandle = 0;
   var _defaultMovieClip = {tabEnabled:false,_focusrect:false,useHandCursor:false};
   var _defaultTextField = {tabEnabled:false,autoSize:"left",embedFonts:false,selectable:false,textColor:734012,antiAliasType:"advanced"};
   function ElementCreater()
   {
   }
   static function getInstance()
   {
      if(_instance == undefined)
      {
         _instance = new org.aswing.ElementCreater();
      }
      return _instance;
   }
   function createMC(position_mc, nameStart, depth)
   {
      return this.createMCWithName(position_mc,this.getAvailableName(position_mc,nameStart),depth);
   }
   function createMCWithName(position_mc, name, depth)
   {
      if(depth == undefined)
      {
         depth = org.aswing.util.DepthManager.getNextAvailableDepth(position_mc);
      }
      var _loc2_ = position_mc.createEmptyMovieClip(name,depth);
      this.initObjectParams(_loc2_,this._defaultMovieClip);
      return _loc2_;
   }
   function attachMC(position_mc, linkage, nameStart, depth)
   {
      return this.attachMCWithName(position_mc,linkage,this.getAvailableName(position_mc,nameStart),depth);
   }
   function attachMCWithName(position_mc, linkage, name, depth)
   {
      if(depth == undefined)
      {
         depth = org.aswing.util.DepthManager.getNextAvailableDepth(position_mc);
      }
      var _loc2_ = position_mc.attachMovie(linkage,name,depth);
      this.initObjectParams(_loc2_,this._defaultMovieClip);
      return _loc2_;
   }
   function createTF(position_mc, nameStart, depth)
   {
      return this.createTFWithName(position_mc,this.getAvailableName(position_mc,nameStart),depth);
   }
   function createTFWithName(position_mc, name, depth)
   {
      if(depth == undefined)
      {
         depth = org.aswing.util.DepthManager.getNextAvailableDepth(position_mc);
      }
      position_mc.createTextField(name,depth,0,0,0,0);
      var _loc2_ = position_mc[name];
      this.initObjectParams(_loc2_,this._defaultTextField);
      return _loc2_;
   }
   function getAvailableName(position_mc, nameStart)
   {
      if(nameStart == undefined)
      {
         nameStart = this._prefix;
      }
      var _loc2_;
      while(this._nextHandle < org.aswing.util.MathUtils.STRING_REPRESENTABLE_MAX)
      {
         _loc2_ = nameStart + this._nextHandle++;
         if(!org.aswing.util.MCUtils.isMovieClipExist(position_mc[_loc2_]))
         {
            return _loc2_;
         }
      }
      this._nextHandle = -1;
      while(this._nextHandle > org.aswing.util.MathUtils.STRING_REPRESENTABLE_MIN)
      {
         _loc2_ = nameStart + this._nextHandle--;
         if(!org.aswing.util.MCUtils.isMovieClipExist(position_mc[_loc2_]))
         {
            return _loc2_;
         }
      }
      trace("there_is_not_any_number_available_for_naming");
      return nameStart + "_there_is_not_any_number_available_for_naming";
   }
   function initObjectParams(target_obj, params_obj)
   {
      if(params_obj == undefined)
      {
         return undefined;
      }
      for(var _loc3_ in params_obj)
      {
         target_obj[_loc3_] = params_obj[_loc3_];
      }
   }
}
