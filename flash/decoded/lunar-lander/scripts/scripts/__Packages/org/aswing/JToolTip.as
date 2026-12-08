class org.aswing.JToolTip extends org.aswing.Container
{
   var comp;
   var compListener;
   var createEventObj;
   var dispatchEvent;
   var getPreferredSize;
   var isShowing;
   var mcPane;
   var mouseMovedListener;
   var offsets;
   var offsetsRelatedToMouse;
   var removeFromContainer;
   var repaint;
   var revalidate;
   var root_mc;
   var setGlobalLocation;
   var setName;
   var setSize;
   var setTriggerEnabled;
   var timer;
   var tipText;
   var waitThenPopupEnabled;
   static var ON_TIP_TEXT_CHANGED = "onTipTextChanged";
   static var ON_TIP_SHOWING = "onTipShowing";
   static var WAIT_TIME = 600;
   static var FAST_OCCUR_TIME = 50;
   static var last_tip_dropped_time = 0;
   function JToolTip()
   {
      super();
      this.setName("JToolTip");
      this.offsets = new org.aswing.geom.Point(4,20);
      this.offsetsRelatedToMouse = true;
      this.waitThenPopupEnabled = true;
      this.compListener = new Object();
      this.compListener[org.aswing.Component.ON_ROLLOVER] = org.aswing.util.Delegate.create(this,this.____compRollOver);
      this.compListener[org.aswing.Component.ON_ROLLOUT] = org.aswing.util.Delegate.create(this,this.____compRollOut);
      this.compListener[org.aswing.Component.ON_HIDDEN] = this.compListener[org.aswing.Component.ON_ROLLOUT];
      this.compListener[org.aswing.Component.ON_DESTROY] = this.compListener[org.aswing.Component.ON_ROLLOUT];
      this.compListener[org.aswing.Component.ON_PRESS] = this.compListener[org.aswing.Component.ON_ROLLOUT];
      this.mouseMovedListener = new Object();
      this.mouseMovedListener.onMouseMove = org.aswing.util.Delegate.create(this,this.__onMouseMoved);
      this.timer = new org.aswing.util.Timer(Infinity);
      this.timer.setRepeats(false);
      this.timer.setInitialDelay(WAIT_TIME);
      this.timer.addActionListener(this.__timeOnAction,this);
      this.setTriggerEnabled(false);
      this.updateUI();
   }
   function startWaitToPopup()
   {
      if(getTimer() - last_tip_dropped_time < FAST_OCCUR_TIME)
      {
         this.timer.setInitialDelay(FAST_OCCUR_TIME);
      }
      else
      {
         this.timer.setInitialDelay(WAIT_TIME);
      }
      this.timer.restart();
      Mouse.addListener(this.mouseMovedListener);
   }
   function stopWaitToPopup()
   {
      this.timer.stop();
      Mouse.removeListener(this.mouseMovedListener);
      last_tip_dropped_time = getTimer();
   }
   function setWaitThenPopupEnabled(b)
   {
      this.waitThenPopupEnabled = b;
   }
   function isWaitThenPopupEnabled()
   {
      return this.waitThenPopupEnabled;
   }
   function __compRollOver(source)
   {
      if(source == this.comp && this.isWaitThenPopupEnabled())
      {
         this.startWaitToPopup();
      }
   }
   function __compRollOut(source)
   {
      if(source == this.comp && this.isWaitThenPopupEnabled())
      {
         this.disposeToolTip();
      }
   }
   function __onMouseMoved()
   {
      if(this.timer.isRunning())
      {
         this.timer.restart();
      }
   }
   function __timeOnAction()
   {
      this.timer.stop();
      this.dispatchEvent(this.createEventObj(ON_TIP_SHOWING));
      this.disposeToolTip();
      this.viewToolTip();
   }
   function viewToolTip()
   {
      if(this.tipText == null)
      {
         return undefined;
      }
      if(this.mcPane == null || !this.mcPane.contains(this))
      {
         this.mcPane = new org.aswing.MCPanel(this.getTargetComponent().getRootAncestorMovieClip(),10000,10000);
         this.mcPane.setLayout(new org.aswing.EmptyLayout());
         this.mcPane.append(this);
      }
      var _loc3_ = this.mcPane.getPanelMC();
      var _loc2_ = new org.aswing.geom.Point();
      if(this.offsetsRelatedToMouse)
      {
         _loc2_.setLocation(_loc3_._xmouse,_loc3_._ymouse);
         _loc3_.localToGlobal(_loc2_);
      }
      else
      {
         _loc2_ = this.getTargetComponent().getGlobalLocation();
      }
      this.moveLocationRelatedTo(_loc2_);
      org.aswing.util.DepthManager.bringToTop(this.root_mc);
   }
   function moveLocationRelatedTo(globalPos)
   {
      if(!this.isShowing())
      {
         return undefined;
      }
      globalPos = new org.aswing.geom.Point(globalPos);
      globalPos.move(this.offsets.x,this.offsets.y);
      var _loc4_ = this.getPreferredSize();
      var _loc3_ = org.aswing.ASWingUtils.getVisibleMaximizedBounds(this.root_mc._parent);
      if(globalPos.x + _loc4_.width > _loc3_.x + _loc3_.width)
      {
         globalPos.x = _loc3_.x + _loc3_.width - _loc4_.width;
      }
      if(globalPos.y + _loc4_.height > _loc3_.y + _loc3_.height)
      {
         globalPos.y = _loc3_.y + _loc3_.height - _loc4_.height;
      }
      if(globalPos.x < _loc3_.x)
      {
         globalPos.x = _loc3_.x;
      }
      if(globalPos.y < _loc3_.y)
      {
         globalPos.y = _loc3_.y;
      }
      globalPos.x = Math.round(globalPos.x);
      globalPos.y = Math.round(globalPos.y);
      this.setGlobalLocation(globalPos);
      this.setSize(_loc4_);
   }
   function showToolTip()
   {
      this.viewToolTip();
   }
   function disposeToolTip()
   {
      this.stopWaitToPopup();
      this.removeFromContainer();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ToolTipUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "ToolTipUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicToolTipUI;
   }
   function setTipText(t)
   {
      if(t != this.tipText)
      {
         this.tipText = t;
         this.dispatchEvent(this.createEventObj(ON_TIP_TEXT_CHANGED));
         if(t == null)
         {
            this.disposeToolTip();
         }
         else if(this.isShowing())
         {
            this.setSize(this.getPreferredSize());
            this.repaint();
            this.revalidate();
         }
      }
   }
   function getTipText()
   {
      return this.tipText;
   }
   function setTargetComponent(c)
   {
      if(c != this.comp)
      {
         this.comp.removeEventListener(this.compListener);
         this.comp = c;
         this.comp.addEventListener(this.compListener);
      }
   }
   function getTargetComponent()
   {
      return this.comp;
   }
   function setOffsets(o)
   {
      this.offsets.setLocation(o);
   }
   function getOffsets()
   {
      return new org.aswing.geom.Point(this.offsets);
   }
   function setOffsetsRelatedToMouse(b)
   {
      this.offsetsRelatedToMouse = b;
   }
   function isOffsetsRelatedToMouse()
   {
      return this.offsetsRelatedToMouse;
   }
   function ____compRollOver(source)
   {
      this.__compRollOver(source);
   }
   function ____compRollOut(source)
   {
      this.__compRollOut(source);
   }
}
