class org.aswing.JWindow extends org.aswing.overflow.JPopup
{
   var actived;
   var append;
   var contentPane;
   var createEventObj;
   var dispatchEvent;
   var displayable;
   var getFocusTraversalPolicy;
   var getHeight;
   var getMinimumSize;
   var getPopupAncestorMC;
   var getWidth;
   var ground_mc;
   var isVisible;
   var keymap;
   var layout;
   var listenerToOwner;
   var lootActiveFrom;
   var owner;
   var revalidate;
   var setName;
   var setSize;
   var toFront;
   var visibleWhenOwnerIconing;
   static var ON_WINDOW_ACTIVATED = "onWindowActived";
   static var ON_WINDOW_DEACTIVATED = "onWindowDeactived";
   static var ON_WINDOW_ICONIFIED = "onWindowIconified";
   static var ON_WINDOW_RESTORED = "onWindowRestored";
   static var ON_WINDOW_MAXIMIZED = "onWindowMaximized";
   function JWindow(owner, modal)
   {
      super(owner,modal);
      this.setName("JWindow");
      this.actived = false;
      this.keymap = new org.aswing.KeyMap();
      this.layout = new org.aswing.WindowLayout();
      this.listenerToOwner[ON_WINDOW_ICONIFIED] = org.aswing.util.Delegate.create(this,this.__ownerIconified);
      this.listenerToOwner[ON_WINDOW_RESTORED] = org.aswing.util.Delegate.create(this,this.__ownerRestored);
      this.listenerToOwner[ON_WINDOW_MAXIMIZED] = this.listenerToOwner[ON_WINDOW_RESTORED];
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.WindowUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "WindowUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicWindowUI;
   }
   function setLayout(layout)
   {
      if(!(layout instanceof org.aswing.WindowLayout))
      {
         trace(this + " Can not set a non-WindowLayout Layout to JWindow");
         throw new Error(this + " Can not set a non-WindowLayout Layout to JWindow");
      }
      var _loc3_ = org.aswing.WindowLayout(this.layout);
      super.setLayout(layout);
      if(_loc3_ != null)
      {
         if(_loc3_.getTitleBar() != null)
         {
            layout.addLayoutComponent(_loc3_.getTitleBar(),org.aswing.WindowLayout.TITLE);
         }
         if(_loc3_.getContentPane() != null)
         {
            layout.addLayoutComponent(_loc3_.getContentPane(),org.aswing.WindowLayout.CONTENT);
         }
      }
   }
   function paintImmediately()
   {
      var _loc3_;
      var _loc4_;
      if(this.displayable && this.isVisible())
      {
         _loc3_ = this.getMinimumSize();
         _loc4_ = new org.aswing.geom.Dimension(Math.max(this.getWidth(),_loc3_.width),Math.max(this.getHeight(),_loc3_.height));
         this.setSize(_loc4_);
         super.paintImmediately();
         this.revalidate();
      }
      else
      {
         super.paintImmediately();
      }
   }
   function getContentPane()
   {
      var _loc2_;
      if(this.contentPane == null)
      {
         _loc2_ = new org.aswing.Container();
         _loc2_.setFocusable(false);
         _loc2_.setLayout(new org.aswing.BorderLayout());
         this.setContentPaneImp(_loc2_);
      }
      return this.contentPane;
   }
   function setContentPane(cp)
   {
      if(cp != this.contentPane)
      {
         if(cp == null)
         {
            trace(this + " Can not set null to be JWindow\'s contentPane!");
            throw new Error(this + " Can not set null to be JWindow\'s contentPane!");
         }
         this.setContentPaneImp(cp);
      }
   }
   function setContentPaneImp(cp)
   {
      this.contentPane.removeFromContainer();
      this.contentPane = cp;
      this.append(this.contentPane,org.aswing.WindowLayout.CONTENT);
   }
   function getKeyMap()
   {
      return this.keymap;
   }
   function getWindowOwner()
   {
      return org.aswing.JWindow(this.owner);
   }
   function getOwnedWindows()
   {
      return getOwnedWindowsWithOwner(this);
   }
   function setVisible(v)
   {
      super.setVisible(v);
      if(v)
      {
         this.setActive(true);
      }
      else
      {
         this.lostActiveAction();
      }
   }
   function disposeProcess()
   {
      this.lostActiveAction();
   }
   function isActive()
   {
      return this.actived;
   }
   function setActive(b)
   {
      if(this.actived != b)
      {
         if(b)
         {
            this.active();
         }
         else
         {
            this.deactive();
         }
      }
   }
   function getWindowAncestorMC()
   {
      return this.getPopupAncestorMC();
   }
   static function getWindows()
   {
      var _loc3_ = org.aswing.overflow.JPopup.getPopupsVector();
      var _loc4_ = new Array();
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < _loc3_.size())
      {
         _loc2_ = _loc3_["get"](_loc1_);
         if(_loc2_ instanceof org.aswing.JWindow)
         {
            _loc4_.push(_loc2_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc4_;
   }
   static function getOwnedWindowsWithOwner(owner)
   {
      var _loc3_ = new Array();
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < org.aswing.overflow.JPopup.getPopupsVector().size())
      {
         _loc2_ = org.aswing.overflow.JPopup(org.aswing.overflow.JPopup.getPopupsVector()["get"](_loc1_));
         if(_loc2_ instanceof org.aswing.JWindow && _loc2_.getOwner() === owner)
         {
            _loc3_.push(_loc2_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc3_;
   }
   function __ownerIconified()
   {
      this.visibleWhenOwnerIconing = this.isVisible();
      if(this.visibleWhenOwnerIconing)
      {
         this.lostActiveAction();
         this.ground_mc._visible = false;
      }
   }
   function __ownerRestored()
   {
      if(this.visibleWhenOwnerIconing)
      {
         this.ground_mc._visible = true;
      }
   }
   function lostActiveAction()
   {
      if(this.isActive())
      {
         this.deactive();
         if(this.getLootActiveFrom() != null && this.getLootActiveFrom().isShowing())
         {
            this.getLootActiveFrom().active();
         }
      }
      this.setLootActiveFrom(null);
   }
   function getLootActiveFrom()
   {
      return this.lootActiveFrom;
   }
   function setLootActiveFrom(activeOwner)
   {
      if(activeOwner.getLootActiveFrom() == this)
      {
         activeOwner.lootActiveFrom = this.lootActiveFrom;
      }
      this.lootActiveFrom = activeOwner;
   }
   function active()
   {
      this.actived = true;
      org.aswing.KeyboardManager.getInstance().registerKeyMap(this.getKeyMap());
      var _loc4_ = org.aswing.overflow.JPopup.getPopupsVector();
      var _loc3_ = 0;
      var _loc2_;
      while(_loc3_ < _loc4_.size())
      {
         _loc2_ = org.aswing.JWindow(_loc4_["get"](_loc3_));
         if(_loc2_ != null && _loc2_ != this)
         {
            if(_loc2_.isActive())
            {
               _loc2_.deactive();
               this.setLootActiveFrom(_loc2_);
            }
         }
         _loc3_ = _loc3_ + 1;
      }
      org.aswing.FocusManager.getCurrentManager().setActiveWindow(this);
      this.focusAtThisWindow();
      this.dispatchEvent(this.createEventObj(ON_WINDOW_ACTIVATED));
   }
   function deactive()
   {
      this.actived = false;
      org.aswing.KeyboardManager.getInstance().unregisterKeyMap(this.getKeyMap());
      org.aswing.FocusManager.getCurrentManager().setActiveWindow(null);
      this.dispatchEvent(this.createEventObj(ON_WINDOW_DEACTIVATED));
   }
   function focusAtThisWindow()
   {
      var _loc3_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
      var _loc4_ = org.aswing.ASWingUtils.getWindowAncestor(_loc3_);
      var _loc2_;
      if(_loc4_ != this)
      {
         _loc2_ = this.getFocusTraversalPolicy().getInitialComponent(this);
         if(_loc2_ != null)
         {
            _loc2_.requestFocus();
         }
      }
   }
   function __onPress()
   {
      super.__onPress();
      this.__activeWhenClicked();
   }
   function __onChildPressed(child)
   {
      super.__onChildPressed(child);
      this.__activeWhenClicked();
   }
   function __activeWhenClicked()
   {
      this.getWindowOwner().toFront();
      if(!this.isActive())
      {
         this.toFront();
         this.active();
      }
   }
}
