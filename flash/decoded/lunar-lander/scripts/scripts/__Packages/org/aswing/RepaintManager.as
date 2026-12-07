class org.aswing.RepaintManager extends org.aswing.EventDispatcher
{
   var afterNextTimeFuncs;
   var beforeNextTimeFuncs;
   var createEventObj;
   var dispatchEvent;
   var repaintQueue;
   var validateQueue;
   static var instance;
   static var ON_BEFORE_PAINT = "onBeforePaint";
   static var ON_AFTER_PAINT = "onAfterPaint";
   function RepaintManager()
   {
      super();
      org.aswing.util.EnterFrameEventDispatcher.addEventListener(this.tick,this);
      this.repaintQueue = new org.aswing.util.HashMap();
      this.validateQueue = new org.aswing.util.HashMap();
      this.afterNextTimeFuncs = new Array();
      this.beforeNextTimeFuncs = new Array();
   }
   static function getInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.RepaintManager();
      }
      return instance;
   }
   function addCallAfterNextPaintTime(func)
   {
      this.afterNextTimeFuncs.push(func);
   }
   function addCallBeforeNextPaintTime(func)
   {
      this.beforeNextTimeFuncs.push(func);
   }
   function addRepaintComponent(com)
   {
      this.repaintQueue.put(com.getID(),com);
   }
   function addInvalidComponent(com)
   {
      var _loc2_ = this.getValidateRootComponent(com);
      if(_loc2_ != null)
      {
         this.validateQueue.put(_loc2_.getID(),_loc2_);
      }
   }
   function addInvalidRootComponent(com)
   {
      this.validateQueue.put(com.getID(),com);
   }
   function getValidateRootComponent(com)
   {
      var _loc2_ = null;
      var _loc1_ = com;
      while(_loc1_ != null)
      {
         if(_loc1_.isValidateRoot())
         {
            _loc2_ = _loc1_;
            break;
         }
         _loc1_ = _loc1_.getParent();
      }
      var _loc4_ = null;
      _loc1_ = _loc2_;
      while(_loc1_ != null)
      {
         if(_loc1_.isVisible())
         {
         }
         _loc1_ = _loc1_.getParent();
      }
      return _loc2_;
   }
   function tick()
   {
      var _loc2_;
      var _loc3_;
      this.dispatchEvent(this.createEventObj(ON_BEFORE_PAINT));
      var _loc7_ = this.beforeNextTimeFuncs;
      this.beforeNextTimeFuncs = new Array();
      _loc3_ = _loc7_.length;
      _loc2_ = -1;
      while((_loc2_ = _loc2_ + 1) < _loc3_)
      {
         _loc7_[_loc2_]();
      }
      var _loc5_ = this.validateQueue.values();
      this.validateQueue.clear();
      _loc3_ = _loc5_.length;
      _loc2_ = -1;
      if(_loc3_ > 0)
      {
      }
      var _loc4_;
      while((_loc2_ = _loc2_ + 1) < _loc3_)
      {
         _loc4_ = org.aswing.Component(_loc5_[_loc2_]);
         _loc4_.validate();
      }
      var _loc8_ = this.repaintQueue.values();
      this.repaintQueue.clear();
      _loc3_ = _loc8_.length;
      _loc2_ = -1;
      while((_loc2_ = _loc2_ + 1) < _loc3_)
      {
         _loc4_ = org.aswing.Component(_loc8_[_loc2_]);
         _loc4_.paintImmediately();
      }
      var _loc6_ = this.afterNextTimeFuncs;
      this.afterNextTimeFuncs = new Array();
      _loc3_ = _loc6_.length;
      _loc2_ = -1;
      while((_loc2_ = _loc2_ + 1) < _loc3_)
      {
         _loc6_[_loc2_]();
      }
      this.dispatchEvent(this.createEventObj(ON_AFTER_PAINT));
   }
}
