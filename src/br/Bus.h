
#pragma once

namespace GuideCraft
{
  struct ControlBlock
  {
    pthread_cond_t cv;
    pthread_mutex_t lock ;
    pthread_rwlock_t rwLock;
  };
  
  class Bus
  {
  public:
    Bus(const std::string& name_)
      : name(name_) {}
    virtual ~Bus() { close(); }

  public:
    void openMaster();
    void openClient();
    void close();

  private:
    std::string getControlShmName() const;

  private:
    const std::string name;
    int shmControlFd{-1}, shmDataFd{-1};
    ControlBlock* controlBlock{nullptr};
    void* dataBlock{nullptr};
  };
  
}
