class org.aswing.JComboBox extends org.aswing.Container
{
   var addEventListener;
   var append;
   var editable;
   var editor;
   var editorLisenter;
   var fireActionEvent;
   var getComponent;
   var getComponentCount;
   var getFont;
   var isEnabled;
   var maximumRowCount;
   var popupList;
   var remove;
   var repaint;
   var revalidate;
   var setName;
   var ui;
   function JComboBox(listData)
   {
      super();
      this.setName("JComboBox");
      this.maximumRowCount = 7;
      this.editable = false;
      this.setEditor(new org.aswing.DefaultComboBoxEditor());
      var _loc4_;
      if(listData != undefined)
      {
         if(listData instanceof org.aswing.ListModel)
         {
            this.setModel(org.aswing.ListModel(listData));
         }
         else
         {
            _loc4_ = listData;
            if(_loc4_ instanceof Array)
            {
               this.setListData(_loc4_);
            }
            else
            {
               this.setListData(null);
            }
         }
      }
      this.updateUI();
   }
   function setUI(ui)
   {
      super.setUI(ui);
   }
   function updateUI()
   {
      this.getPopupList().updateUI();
      this.editor.getEditorComponent().updateUI();
      this.setUI(org.aswing.plaf.ComboBoxUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "ComboBoxUI";
   }
   function getUI()
   {
      return org.aswing.plaf.ComboBoxUI(this.ui);
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicComboBoxUI;
   }
   function addActionListener(func, obj)
   {
      return this.addEventListener(org.aswing.EventDispatcher.ON_ACT,func,obj);
   }
   function getPopupList()
   {
      if(this.popupList == null)
      {
         this.popupList = new org.aswing.overflow.JList();
         this.popupList.setFont(this.getFont());
      }
      return this.popupList;
   }
   function setMaximumRowCount(count)
   {
      this.maximumRowCount = count;
   }
   function getMaximumRowCount()
   {
      return this.maximumRowCount;
   }
   function getListCellFactory()
   {
      return this.getPopupList().getCellFactory();
   }
   function setListCellFactory(newFactory)
   {
      this.getPopupList().setCellFactory(newFactory);
   }
   function setEditor(anEditor)
   {
      if(anEditor == null)
      {
         return undefined;
      }
      var _loc2_ = this.editor;
      if(_loc2_ != null)
      {
         _loc2_.removeEventListener(this.editorLisenter);
         this.remove(_loc2_.getEditorComponent());
      }
      this.editor = anEditor;
      this.editor.setEditable(this.isEditable());
      this.append(this.editor.getEditorComponent());
      this.editor.getEditorComponent().setFont(this.getFont());
      this.editorLisenter = this.editor.addActionListener(this.__editorActed,this);
      this.revalidate();
   }
   function getEditor()
   {
      return this.editor;
   }
   function setFont(newFont)
   {
      super.setFont(newFont);
      this.getPopupList().setFont(newFont);
      this.getEditor().getEditorComponent().setFont(newFont);
   }
   function setEditable(aFlag)
   {
      this.editable = aFlag;
      this.getEditor().setEditable(aFlag);
   }
   function isEditable()
   {
      return this.editable;
   }
   function setEnabled(b)
   {
      if(b != this.isEnabled())
      {
         this.repaint();
      }
      super.setEnabled(b);
      var _loc3_ = 0;
      var _loc4_;
      while(_loc3_ < this.getComponentCount())
      {
         _loc4_ = this.getComponent(_loc3_);
         if(_loc4_ == this.getEditor().getEditorComponent())
         {
            this.getEditor().setEditable(b && this.isEditable());
         }
         else
         {
            _loc4_.setEnabled(b);
         }
         _loc3_ = _loc3_ + 1;
      }
   }
   function setListData(ld)
   {
      this.getPopupList().setListData(ld);
   }
   function setModel(m)
   {
      this.getPopupList().setModel(m);
   }
   function getModel()
   {
      return this.getPopupList().getModel();
   }
   function showPopup()
   {
      this.setPopupVisible(true);
   }
   function hidePopup()
   {
      this.setPopupVisible(false);
   }
   function setPopupVisible(v)
   {
      this.getUI().setPopupVisible(this,v);
   }
   function isPopupVisible()
   {
      return this.getUI().isPopupVisible(this);
   }
   function setSelectedItem(anObject)
   {
      this.getEditor().setValue(anObject);
      var _loc2_ = this.indexInModel(anObject);
      if(_loc2_ >= 0)
      {
         this.getPopupList().setSelectedIndex(_loc2_);
         this.getPopupList().ensureIndexIsVisible(_loc2_);
      }
      this.getEditor().selectAll();
      this.fireActionEvent();
   }
   function getSelectedItem()
   {
      return this.getEditor().getValue();
   }
   function setSelectedIndex(anIndex)
   {
      var _loc3_ = this.getModel().getSize();
      if(anIndex < 0 || anIndex >= _loc3_)
      {
         this.getEditor().setValue(null);
      }
      else
      {
         this.getEditor().setValue(this.getModel().getElementAt(anIndex));
         this.getPopupList().setSelectedIndex(anIndex);
         this.getPopupList().ensureIndexIsVisible(anIndex);
      }
      this.fireActionEvent();
   }
   function getSelectedIndex()
   {
      return this.indexInModel(this.getEditor().getValue());
   }
   function getItemCount()
   {
      return this.getModel().getSize();
   }
   function getItemAt(index)
   {
      return this.getModel().getElementAt(index);
   }
   function __editorActed()
   {
      this.setSelectedItem(this.getEditor().getValue());
   }
   function indexInModel(value)
   {
      var _loc3_ = this.getModel();
      var _loc4_ = _loc3_.getSize();
      var _loc2_ = 0;
      while(_loc2_ < _loc4_)
      {
         if(_loc3_.getElementAt(_loc2_) == value)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
}
