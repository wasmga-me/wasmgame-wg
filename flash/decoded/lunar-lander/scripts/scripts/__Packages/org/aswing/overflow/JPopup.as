class org.aswing.overflow.JPopup extends org.aswing.Container
{
   var addEventListener;
   var bounds;
   var createEventObj;
   var dispatchEvent;
   var displayable;
   var focusCycleRoot;
   var getFocusTraversalPolicy;
   var getParent;
   var getPreferredSize;
   var getX;
   var getY;
   var ground_mc;
   var isDisplayable;
   var isVisible;
   var lastLAF;
   var layout;
   var listenerToOwner;
   var modal;
   var modalMC;
   var mouseMoveListener;
   var owner;
   var parent;
   var removeFromContainer;
   var root_mc;
   var setName;
   var setSize;
   var stageResizeListener;
   var visible;
   static var popups;
   static var ON_WINDOW_OPENED = "onWindowOpened";
   static var ON_WINDOW_CLOSED = "onWindowClosed";
   static var ON_WINDOW_CLOSING = "onWindowClosing";
   function JPopup(owner, modal)
   {
      super();
      this.setName("JPopup");
      this.owner = owner != undefined ? owner : org.aswing.ASWingUtils.getRootMovieClip();
      this.modal = modal != undefined ? modal : false;
      this.visible = false;
      this.layout = new org.aswing.BorderLayout();
      this.lastLAF = org.aswing.UIManager.getLookAndFeel();
      this.addEventListener(org.aswing.Component.ON_MOVED,this.__resetModalMCOnMouseMoved,this);
      this.listenerToOwner = new Object();
      this.stageResizeListener = org.aswing.EventDispatcher.createEventListener("onResize",this.onStageResized,this);
   }
   function isValidateRoot()
   {
      return this.getParent() != null;
   }
   function getOwner()
   {
      return this.owner;
   }
   function getPopupOwner()
   {
      return org.aswing.overflow.JPopup(this.owner);
   }
   function changeOwner(owner)
   {
      if(this.owner != owner)
      {
         if(this.isDisplayable())
         {
            return false;
         }
         this.owner = owner;
      }
      return true;
   }
   function setModal(m)
   {
      if(this.modal != m)
      {
         this.modal = m;
         this.modalMC._visible = this.modal;
      }
   }
   function isModal()
   {
      return this.modal;
   }
   function show()
   {
      this.setVisible(true);
   }
   function setVisible(v)
   {
      if(v != this.visible || v && !org.aswing.util.MCUtils.isMovieClipExist(this.root_mc))
      {
         super.setVisible(v);
         if(v)
         {
            if(!this.isDisplayable())
            {
               this.createPopupContents();
            }
            this.resetModalMC();
            Stage.addListener(this.stageResizeListener);
            this.dispatchEvent(this.createEventObj(ON_WINDOW_OPENED));
         }
         else
         {
            Stage.removeListener(this.stageResizeListener);
            this.dispatchEvent(this.createEventObj(ON_WINDOW_CLOSED));
         }
      }
      if(v)
      {
         this.toFront();
      }
   }
   function renderAtBackground()
   {
      this.setVisible(true);
      this.root_mc._visible = false;
   }
   function hide()
   {
      this.setVisible(false);
   }
   function dispose()
   {
      var _loc4_;
      var _loc2_;
      var _loc3_;
      var _loc5_;
      if(this.isDisplayable())
      {
         this.visible = false;
         getPopupsVector().remove(this);
         this.getPopupOwner().removeEventListener(this.listenerToOwner);
         _loc4_ = this.getOwnedPopups();
         _loc2_ = 0;
         while(_loc2_ < _loc4_.length)
         {
            _loc3_ = org.aswing.overflow.JPopup(_loc4_[_loc2_]);
            _loc3_.dispose();
            _loc2_ = _loc2_ + 1;
         }
         this.disposeProcess();
         _loc5_ = this.parent;
         this.removeFromContainer();
         _loc5_.destroy();
         this.ground_mc.unloadMovie();
         this.ground_mc.removeMovieClip();
         this.ground_mc = null;
         Stage.removeListener(this.stageResizeListener);
         this.dispatchEvent(this.createEventObj(ON_WINDOW_CLOSED));
      }
   }
   function disposeProcess()
   {
   }
   function pack()
   {
      this.setSize(this.getPreferredSize());
   }
   function toBack()
   {
      if(this.displayable && this.visible)
      {
         if(!org.aswing.util.DepthManager.isBottom(this.ground_mc,this.getOwnerRootMC()))
         {
            org.aswing.util.DepthManager.bringToBottom(this.ground_mc,this.getOwnerRootMC());
         }
      }
   }
   function toFront()
   {
      if(this.displayable && this.visible)
      {
         if(!org.aswing.util.DepthManager.isTop(this.ground_mc))
         {
            org.aswing.util.DepthManager.bringToTop(this.ground_mc);
         }
      }
   }
   function getOwnedPopups()
   {
      return getOwnedPopupsWithOwner(this);
   }
   static function getPopupsVector()
   {
      if(popups == undefined)
      {
         popups = new org.aswing.util.Vector();
      }
      return popups;
   }
   static function getPopups()
   {
      return getPopupsVector().toArray();
   }
   static function getOwnedPopupsWithOwner(owner)
   {
      var _loc3_ = new Array();
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < getPopupsVector().size())
      {
         _loc2_ = org.aswing.overflow.JPopup(getPopupsVector()["get"](_loc1_));
         if(_loc2_.getOwner() === owner)
         {
            _loc3_.push(_loc2_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc3_;
   }
   function getPopupAncestorMC()
   {
      var _loc2_ = this;
      while(_loc2_.getPopupOwner() != null)
      {
         _loc2_ = _loc2_.getPopupOwner();
      }
      return MovieClip(_loc2_.getOwner());
   }
   function getModalMC()
   {
      return this.modalMC;
   }
   function resetModalMC()
   {
      if(!this.isModal())
      {
         this.modalMC._y = 1.7976931348623157e+308;
         this.modalMC._visible = false;
         return undefined;
      }
      this.modalMC._visible = true;
      var _loc2_ = org.aswing.ASWingUtils.getVisibleMaximizedBounds(this.ground_mc);
      this.modalMC._width = Stage.width + 200;
      this.modalMC._height = Stage.height + 200;
      this.modalMC._x = _loc2_.x - this.getX() - 100;
      this.modalMC._y = _loc2_.y - this.getY() - 100;
   }
   function __resetModalMCOnMouseMoved()
   {
      this.resetModalMC();
   }
   function initialize()
   {
      super.initialize();
      this.ground_mc._visible = this.isVisible();
   }
   function doLayout()
   {
      super.doLayout();
      this.ground_mc._visible = this.isVisible();
   }
   function getDepth()
   {
      return this.ground_mc.getDepth();
   }
   function swapDepths(target)
   {
      this.ground_mc.swapDepths(target);
   }
   function startDrag()
   {
      if(this.mouseMoveListener == null)
      {
         this.mouseMoveListener = new Object();
         this.mouseMoveListener.onMouseMove = org.aswing.util.Delegate.create(this,this.__onDrag);
      }
      this.root_mc.startDrag(false);
      Mouse.removeListener(this.mouseMoveListener);
      Mouse.addListener(this.mouseMoveListener);
   }
   function __onDrag()
   {
      var _loc3_ = new org.aswing.geom.Point(this.bounds.x,this.bounds.y);
      this.bounds.x = this.root_mc._x;
      this.bounds.y = this.root_mc._y;
      var _loc2_ = this.bounds.getLocation();
      if(!_loc2_.equals(_loc3_))
      {
         this.dispatchEvent(this.createEventObj(org.aswing.Component.ON_MOVED,_loc3_,_loc2_));
         updateAfterEvent();
      }
   }
   function stopDrag()
   {
      this.root_mc.stopDrag();
      Mouse.removeListener(this.mouseMoveListener);
      this.__onDrag();
   }
   function setFocusCycleRoot(focusCycleRoot)
   {
      this.focusCycleRoot = true;
   }
   function isFocusCycleRoot()
   {
      return true;
   }
   function getFocusCycleRootAncestor()
   {
      return null;
   }
   function focusAtThisPopup()
   {
      var _loc4_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
      var _loc3_ = org.aswing.ASWingUtils.getPopupAncestor(_loc4_);
      var _loc2_;
      if(_loc3_ != this)
      {
         _loc2_ = this.getFocusTraversalPolicy().getDefaultComponent(this);
         if(_loc2_ != null)
         {
            _loc2_.requestFocus();
         }
      }
   }
   function createMCForOwnedPopup()
   {
      return org.aswing.Component.creater.createMC(this.ground_mc,"ground_mc");
   }
   function getOwnerRootMC()
   {
      return this.getPopupOwner().root_mc;
   }
   function createPopupContents()
   {
      var _loc4_;
      var _loc2_;
      if(org.aswing.util.ObjectUtils.isMovieClip(this.owner))
      {
         _loc4_ = MovieClip(this.owner);
         this.ground_mc = org.aswing.Component.creater.createMC(_loc4_,"ground_mc");
      }
      else
      {
         if(!(this.owner instanceof org.aswing.overflow.JPopup))
         {
            trace(this + " JPopup\'s owner is not a mc or JPopup, owner is : " + this.owner);
            throw new Error(this + " JPopup\'s owner is not a mc or JPopup, owner is : " + this.owner);
         }
         _loc2_ = org.aswing.overflow.JPopup(this.owner);
         _loc2_.show();
         this.ground_mc = _loc2_.createMCForOwnedPopup();
         _loc2_.addEventListener(this.listenerToOwner);
      }
      if(this.lastLAF != org.aswing.UIManager.getLookAndFeel())
      {
         org.aswing.ASWingUtils.updateComponentTreeUI(this);
         this.lastLAF = org.aswing.UIManager.getLookAndFeel();
      }
      var _loc3_ = new org.aswing.MCPanel(this.ground_mc,10000,10000);
      _loc3_.append(this);
   }
   function create()
   {
      if(getPopupsVector().contains(this))
      {
         getPopupsVector().remove(this);
      }
      getPopupsVector().append(this);
      this.createModalMC();
      super.create();
   }
   function createModalMC()
   {
      this.modalMC = org.aswing.Component.creater.createMC(this.root_mc,"modal_mc");
      this.modalMC.tabEnabled = false;
      this.modalMC.onPress = null;
      this.modalMC.onRelease = null;
      this.modalMC._visible = this.modal;
      this.modalMC.clear();
      var _loc2_ = new org.aswing.ASColor(0,0);
      var _loc3_ = new org.aswing.graphics.Graphics(this.modalMC);
      _loc3_.fillRectangle(new org.aswing.graphics.SolidBrush(_loc2_),0,0,1,1);
   }
   function onStageResized()
   {
      this.resetModalMC();
   }
}
