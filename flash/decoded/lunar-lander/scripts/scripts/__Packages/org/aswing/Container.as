class org.aswing.Container extends org.aswing.Component
{
   var children;
   var createEventObj;
   var dispatchEvent;
   var displayable;
   var focusCycleRoot;
   var focusTraversalPolicy;
   var focusTraversalPolicyProvider;
   var layout;
   var parent;
   var target_mc;
   var ui;
   var valid;
   static var ON_COM_ADDED = "onComponentAdded";
   static var ON_COM_REMOVED = "onComponentRemoved";
   function Container()
   {
      super();
      this.setName("Container");
      this.children = new Array();
      this.layout = new org.aswing.EmptyLayout();
      this.focusCycleRoot = false;
      this.focusTraversalPolicyProvider = false;
   }
   function setLayout(layout)
   {
      this.layout = layout;
      this.revalidate();
   }
   function getLayout()
   {
      return this.layout;
   }
   function invalidate()
   {
      this.layout.invalidateLayout(this);
      super.invalidate();
   }
   function validate()
   {
      var _loc2_;
      if(!this.valid)
      {
         this.doLayout();
         _loc2_ = 0;
         while(_loc2_ < this.children.length)
         {
            this.children[_loc2_].validate();
            _loc2_ = _loc2_ + 1;
         }
         this.valid = true;
      }
   }
   function doLayout()
   {
      super.doLayout();
      if(this.displayable && this.isVisible())
      {
         this.layout.layoutContainer(this);
      }
   }
   function addTo(parent)
   {
      super.addTo(parent);
      var _loc3_;
      if(this.displayable)
      {
         _loc3_ = 0;
         while(_loc3_ < this.children.length)
         {
            this.children[_loc3_].addTo(this);
            _loc3_ = _loc3_ + 1;
         }
      }
   }
   function destroy()
   {
      var _loc3_ = 0;
      while(_loc3_ < this.children.length)
      {
         this.children[_loc3_].destroy();
         _loc3_ = _loc3_ + 1;
      }
      super.destroy();
   }
   function createChildMC(nameStart)
   {
      return org.aswing.Component.creater.createMC(this.target_mc,nameStart);
   }
   function append(com, constraints)
   {
      this.insert(-1,com,constraints);
   }
   function insert(i, com, constraints)
   {
      if(i > this.getComponentCount())
      {
         trace("illegal component position when insert comp to container");
         throw new Error("illegal component position when insert comp to container");
      }
      var _loc2_;
      if(com instanceof org.aswing.Container)
      {
         _loc2_ = this;
         while(_loc2_ != null)
         {
            if(_loc2_ == com)
            {
               trace("adding container\'s parent to itself");
               throw new Error("adding container\'s parent to itself");
            }
            _loc2_ = _loc2_.getParent();
         }
      }
      if(com.getParent() != null)
      {
         com.removeFromContainer();
      }
      com.addTo(this);
      if(i < 0)
      {
         this.children.push(com);
      }
      else
      {
         this.children.splice(i,0,com);
      }
      this.layout.addLayoutComponent(com,constraints != undefined ? constraints : com.getConstraints());
      this.dispatchEvent(this.createEventObj(ON_COM_ADDED,com));
      if(this.valid)
      {
         this.invalidate();
      }
   }
   function remove(com)
   {
      var _loc2_ = this.getIndex(com);
      if(_loc2_ >= 0)
      {
         return this.removeAt(_loc2_);
      }
      return null;
   }
   function removeAt(i)
   {
      if(i < 0)
      {
         return null;
      }
      var _loc2_ = this.children[i];
      if(_loc2_ != null)
      {
         this.layout.removeLayoutComponent(_loc2_);
         this.children.splice(i,1);
         this.dispatchEvent(this.createEventObj(ON_COM_REMOVED,_loc2_));
         _loc2_.destroy();
         _loc2_.parent = null;
         if(this.valid)
         {
            this.invalidate();
         }
      }
      return _loc2_;
   }
   function removeAll()
   {
      while(this.children.length > 0)
      {
         this.removeAt(this.children.length - 1);
      }
   }
   function contains(com)
   {
      return this.getIndex(com) >= 0;
   }
   function getComponent(index)
   {
      return this.children[index];
   }
   function getIndex(com)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.children.length)
      {
         if(com == this.children[_loc2_])
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function getComponentCount()
   {
      return this.children.length;
   }
   function isAncestorOf(c)
   {
      var _loc2_ = c.getParent();
      if(c == null || _loc2_ == null)
      {
         return false;
      }
      while(_loc2_ != null)
      {
         if(_loc2_ == this)
         {
            return true;
         }
         _loc2_ = _loc2_.getParent();
      }
      return false;
   }
   function setFocusCycleRoot(focusCycleRoot)
   {
      this.focusCycleRoot = focusCycleRoot;
   }
   function isFocusCycleRoot()
   {
      return this.focusCycleRoot;
   }
   function isFocusCycleRootOfContainer(container)
   {
      if(this.isFocusCycleRoot() && container == this)
      {
         return true;
      }
      return super.isFocusCycleRootOfContainer(container);
   }
   function setFocusTraversalPolicy(policy)
   {
      this.focusTraversalPolicy = policy;
   }
   function getFocusTraversalPolicy()
   {
      if(!this.isFocusTraversalPolicyProvider() && !this.isFocusCycleRoot())
      {
         return null;
      }
      var _loc2_ = this.focusTraversalPolicy;
      if(_loc2_ != null)
      {
         return _loc2_;
      }
      var _loc3_ = this.getFocusCycleRootAncestor();
      if(_loc3_ != null)
      {
         return _loc3_.getFocusTraversalPolicy();
      }
      return org.aswing.FocusManager.getCurrentManager().getDefaultFocusTraversalPolicy();
   }
   function isFocusTraversalPolicySet()
   {
      return this.focusTraversalPolicy != null;
   }
   function setFocusTraversalPolicyProvider(provider)
   {
      this.focusTraversalPolicyProvider = provider;
   }
   function isFocusTraversalPolicyProvider()
   {
      return this.focusTraversalPolicyProvider;
   }
   function transferFocusDownCycle()
   {
      var _loc2_;
      if(this.isFocusCycleRoot())
      {
         org.aswing.FocusManager.getCurrentManager().setCurrentFocusCycleRoot(this);
         _loc2_ = this.getFocusTraversalPolicy().getDefaultComponent(this);
         if(_loc2_ != null)
         {
            _loc2_.requestFocus();
         }
      }
   }
   function findTraversalRoot()
   {
      var _loc3_ = org.aswing.FocusManager.getCurrentManager().getCurrentFocusCycleRoot();
      var _loc2_;
      if(_loc3_ == this)
      {
         _loc2_ = this;
      }
      else
      {
         _loc2_ = this.getFocusCycleRootAncestor();
         if(_loc2_ == null)
         {
            _loc2_ = this;
         }
      }
      if(_loc2_ != _loc3_)
      {
         org.aswing.FocusManager.getCurrentManager().setCurrentFocusCycleRoot(_loc2_);
      }
      return _loc2_;
   }
   function transferFocus()
   {
      var _loc3_;
      var _loc5_;
      var _loc4_;
      var _loc7_;
      var _loc6_;
      if(this.isFocusCycleRoot())
      {
         _loc3_ = this.findTraversalRoot();
         _loc5_ = this;
         while(_loc3_ != null && (_loc4_ = _loc3_.getFocusCycleRootAncestor()) != null && !(_loc3_.isShowing() && _loc3_.isFocusable() && _loc3_.isEnabled()))
         {
            _loc5_ = _loc3_;
            _loc3_ = _loc4_;
         }
         if(_loc3_ != null)
         {
            _loc7_ = _loc3_.getFocusTraversalPolicy();
            _loc6_ = _loc7_.getComponentAfter(_loc3_,_loc5_);
            if(_loc6_ == null)
            {
               _loc6_ = _loc7_.getDefaultComponent(_loc3_);
            }
            if(_loc6_ != null)
            {
               return _loc6_.requestFocus();
            }
         }
         return false;
      }
      return super.transferFocus();
   }
   function transferFocusBackward()
   {
      var _loc3_;
      var _loc4_;
      var _loc6_;
      var _loc5_;
      if(this.isFocusCycleRoot())
      {
         _loc3_ = this.findTraversalRoot();
         _loc4_ = this;
         while(_loc3_ != null && !(_loc3_.isShowing() && _loc3_.isFocusable() && _loc3_.isEnabled()))
         {
            _loc4_ = _loc3_;
            _loc3_ = _loc4_.getFocusCycleRootAncestor();
         }
         if(_loc3_ != null)
         {
            _loc6_ = _loc3_.getFocusTraversalPolicy();
            _loc5_ = _loc6_.getComponentBefore(_loc3_,_loc4_);
            if(_loc5_ == null)
            {
               _loc5_ = _loc6_.getDefaultComponent(_loc3_);
            }
            if(_loc5_ != null)
            {
               return _loc5_.requestFocus();
            }
         }
         return false;
      }
      return super.transferFocusBackward();
   }
   function countMinimumSize()
   {
      var _loc3_ = null;
      if(this.ui != null)
      {
         _loc3_ = this.ui.getMinimumSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = this.layout.minimumLayoutSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = super.countMinimumSize();
      }
      return _loc3_;
   }
   function countMaximumSize()
   {
      var _loc3_ = null;
      if(this.ui != null)
      {
         _loc3_ = this.ui.getMaximumSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = this.layout.maximumLayoutSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = super.countMaximumSize();
      }
      return _loc3_;
   }
   function countPreferredSize()
   {
      var _loc3_ = null;
      if(this.ui != null)
      {
         _loc3_ = this.ui.getPreferredSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = this.layout.preferredLayoutSize(this);
      }
      if(_loc3_ == null)
      {
         _loc3_ = super.countPreferredSize();
      }
      return _loc3_;
   }
   function __onChildPressed(child)
   {
      this.parent.__onChildPressed(child);
   }
}
