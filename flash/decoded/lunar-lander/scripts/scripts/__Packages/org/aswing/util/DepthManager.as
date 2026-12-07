class org.aswing.util.DepthManager
{
   static var MAX_DEPTH = 1048575;
   static var MIN_DEPTH = 0;
   function DepthManager()
   {
   }
   static function bringToBottom(mc, exceptMC)
   {
      var _loc7_ = mc._parent;
      if(_loc7_ == null)
      {
         return undefined;
      }
      if(mc.getDepth() == MIN_DEPTH)
      {
         return undefined;
      }
      var _loc8_ = exceptMC != undefined ? exceptMC.getDepth() + 1 : MIN_DEPTH;
      if(_loc7_.getInstanceAtDepth(_loc8_) == undefined)
      {
         mc.swapDepths(_loc8_);
         return undefined;
      }
      var _loc2_ = createMCSequenced(_loc7_);
      if(mc == _loc2_[0])
      {
         return undefined;
      }
      if(mc == _loc2_[1] && exceptMC == _loc2_[0])
      {
         return undefined;
      }
      if(exceptMC != undefined && exceptMC != _loc2_[0])
      {
         trace("The exceptMC is not at the bottom currently!");
         throw new Error("The exceptMC is not at the bottom currently!");
      }
      var _loc5_ = exceptMC != undefined ? 1 : 0;
      var _loc3_ = mc;
      var _loc1_ = _loc5_;
      while(_loc2_[_loc1_] != mc)
      {
         _loc3_.swapDepths(_loc2_[_loc1_]);
         _loc3_ = _loc2_[_loc1_];
         _loc1_ = _loc1_ + 1;
      }
   }
   static function bringToTop(mc)
   {
      var _loc6_ = mc._parent;
      if(_loc6_ == null)
      {
         return undefined;
      }
      var _loc5_ = _loc6_.getNextHighestDepth();
      if(mc.getDepth() == _loc5_ - 1)
      {
         return undefined;
      }
      if(_loc5_ < MAX_DEPTH)
      {
         mc.swapDepths(_loc5_);
         return undefined;
      }
      var _loc2_ = createMCSequenced(_loc6_);
      if(mc == _loc2_[_loc2_.length - 1])
      {
         return undefined;
      }
      var _loc3_ = mc;
      var _loc1_ = _loc2_.length - 1;
      while(_loc2_[_loc1_] != mc)
      {
         _loc3_.swapDepths(_loc2_[_loc1_]);
         _loc3_ = _loc2_[_loc1_];
         _loc1_ = _loc1_ - 1;
      }
   }
   static function isTop(mc)
   {
      var _loc1_ = mc._parent;
      if(_loc1_ == null)
      {
         return true;
      }
      var _loc2_ = _loc1_.getNextHighestDepth();
      return mc.getDepth() == _loc2_ - 1;
   }
   static function isBottom(mc, exceptMC)
   {
      var _loc4_ = mc._parent;
      if(_loc4_ == null)
      {
         return true;
      }
      var _loc3_ = mc.getDepth();
      if(_loc3_ == MIN_DEPTH)
      {
         return true;
      }
      var _loc1_ = MIN_DEPTH;
      var _loc2_;
      while(_loc1_ < _loc3_)
      {
         _loc2_ = _loc4_.getInstanceAtDepth(_loc1_);
         if(_loc2_ != undefined && _loc2_ != exceptMC)
         {
            return false;
         }
         _loc1_ = _loc1_ + 1;
      }
      return true;
   }
   static function isJustBelow(mc, aboveMC)
   {
      var _loc3_ = mc._parent;
      if(_loc3_ == null)
      {
         return false;
      }
      if(aboveMC._parent != _loc3_)
      {
         return false;
      }
      if(mc.getDepth() >= aboveMC.getDepth())
      {
         return false;
      }
      var _loc1_ = aboveMC.getDepth() - 1;
      var _loc2_;
      while(_loc1_ >= MIN_DEPTH)
      {
         _loc2_ = _loc3_.getInstanceAtDepth(_loc1_);
         if(_loc2_ != null)
         {
            if(_loc2_ == mc)
            {
               return true;
            }
            return false;
         }
         _loc1_ = _loc1_ - 1;
      }
      return false;
   }
   static function isJustAbove(mc, belowMC)
   {
      return isJustBelow(belowMC,mc);
   }
   static function getNextAvailableDepth(mc)
   {
      var _loc3_ = mc.getNextHighestDepth();
      if(_loc3_ >= MIN_DEPTH && _loc3_ < MAX_DEPTH)
      {
         return _loc3_;
      }
      var _loc1_ = 0;
      while(_loc1_ < MAX_DEPTH)
      {
         if(mc.getInstanceAtDepth(_loc1_) == undefined)
         {
            return _loc1_;
         }
         _loc1_ = _loc1_ + 1;
      }
      trace("Warnning : There is no any available depth in " + mc);
      return -1;
   }
   static function createMCSequenced(parent)
   {
      var _loc2_ = new Array();
      for(var _loc3_ in parent)
      {
         if(org.aswing.util.ObjectUtils.isMovieClip(parent[_loc3_]))
         {
            _loc2_.push(parent[_loc3_]);
         }
      }
      _loc2_.sort(depthComparator);
      return _loc2_;
   }
   static function depthComparator(a, b)
   {
      if(a.getDepth() > b.getDepth())
      {
         return 1;
      }
      return -1;
   }
}
